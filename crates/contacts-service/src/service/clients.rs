//! One task per connection: `hello` and the state first, then the state on
//! every change, `changed` when contacts or groups moved, and the answers
//! to its requests (reads from the index, writes through the loop).

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use spectra_contacts_core::model::{ContactsInfo, MergeChoices};
use spectra_contacts_core::protocol::{ClientMsg, ServerMsg, line};
use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, NextLine};
use spectra_rt::net::{UnixListener, UnixStream};
use spectra_rt::sync::broadcast::error::RecvError;
use spectra_rt::sync::mpsc::{self, UnboundedSender};
use spectra_rt::sync::{oneshot, watch};

use crate::domain::merge;
use crate::hub::{Bus, Event};
use crate::ports::{Chooser, Chosen};
use crate::run::{Data, Op, Request, checked};

pub enum Control {
    Host(bool),
    Quit,
    Accounts,
}

pub struct Ctx {
    pub bus: Bus,
    pub info: watch::Receiver<ContactsInfo>,
    pub data: Arc<Data>,
    pub chooser: Arc<dyn Chooser>,
    pub ops: UnboundedSender<Request>,
    pub bye: watch::Receiver<bool>,
    pub control: UnboundedSender<Control>,
    pub accounts: crate::accounts::Handle,
    pub hello: String,
    /// How long a merge can be undone before it is written.
    pub undo: Duration,
    pub clients: AtomicUsize,
    pub closing: AtomicBool,
}

pub async fn serve(listener: UnixListener, ctx: Arc<Ctx>) {
    let mut conns = spectra_rt::JoinSet::new();
    loop {
        spectra_rt::select! {
            a = listener.accept() => match a {
                Ok((s, _)) => { conns.spawn(client(s, ctx.clone())); },
                Err(_) => spectra_rt::time::sleep(Duration::from_millis(100)).await,
            },
            Some(_) = conns.join_next() => {},
        }
    }
}

fn state(i: &ContactsInfo) -> String {
    line(&ServerMsg::State {
        contacts: Box::new(i.clone()),
    })
}

/// A write through the loop; its answer comes back as `saved`.
fn write(ctx: &Ctx, out: &UnboundedSender<ServerMsg>, req: String, op: Op) {
    send_write(&ctx.ops, out, req, op);
}

fn saved(req: String, r: Result<Option<String>, String>) -> ServerMsg {
    match r {
        Ok(id) => ServerMsg::Saved {
            req,
            ok: true,
            id,
            error: None,
        },
        Err(e) => ServerMsg::Saved {
            req,
            ok: false,
            id: None,
            error: Some(e),
        },
    }
}

fn send_write(
    ops: &UnboundedSender<Request>,
    out: &UnboundedSender<ServerMsg>,
    req: String,
    op: Op,
) {
    let (tx, rx) = oneshot::channel();
    if ops
        .send(Request {
            op,
            reply: Some(tx),
        })
        .is_err()
    {
        let _ = out.send(saved(req, Err("stopping".into())));
        return;
    }
    let out = out.clone();
    spectra_rt::spawn(async move {
        let r = rx.await.unwrap_or_else(|_| Err("stopping".into()));
        let _ = out.send(saved(req, r));
    });
}

/// A connection's merges still in their undo window, by `req`; set: either
/// undone or being written.
type Pending = HashMap<String, Arc<AtomicBool>>;

/// Checks the merge now (a refusal is said at once), writes it after the
/// undo window. A client that leaves meanwhile does not stop it.
fn merge(
    ctx: &Ctx,
    out: &UnboundedSender<ServerMsg>,
    pending: &mut Pending,
    req: String,
    (ids, etags, choices): (Vec<String>, Vec<Option<String>>, MergeChoices),
) {
    if let Err(e) = checked(&ctx.data.index(), &ids, &etags, &choices) {
        let _ = out.send(saved(req, Err(e.into())));
        return;
    }
    let done = Arc::new(AtomicBool::new(false));
    pending.insert(req.clone(), done.clone());
    let (ops, out, wait) = (ctx.ops.clone(), out.clone(), ctx.undo);
    spectra_rt::spawn(async move {
        spectra_rt::time::sleep(wait).await;
        if !done.swap(true, Ordering::SeqCst) {
            let op = Op::Merge {
                ids,
                etags,
                choices,
            };
            send_write(&ops, &out, req, op);
        }
    });
}

/// The desktop's file chooser, open as long as the user takes.
fn pick(ctx: &Ctx, out: &UnboundedSender<ServerMsg>, req: String) {
    let (chooser, out) = (ctx.chooser.clone(), out.clone());
    spectra_rt::spawn(async move {
        let (path, fallback) = match chooser.pick().await {
            Ok(Chosen::File(p)) => (p.to_string_lossy().into_owned(), false),
            Ok(Chosen::Cancelled) => (String::new(), false),
            Ok(Chosen::Unavailable) => (String::new(), true),
            Err(e) => {
                eprintln!("contacts: {e}");
                (String::new(), true)
            }
        };
        let _ = out.send(ServerMsg::Picked {
            req,
            path,
            fallback,
        });
    });
}

fn on_line(l: &str, ctx: &Ctx, out: &UnboundedSender<ServerMsg>, pending: &mut Pending) {
    let m = match serde_json::from_str::<ClientMsg>(l) {
        Ok(m) => m,
        Err(_) => {
            eprintln!("contacts: a client sent a line it should not");
            let _ = out.send(ServerMsg::Error {
                message: "unknown request".into(),
            });
            return;
        }
    };
    let ix = || ctx.data.index();
    let send = |m| {
        let _ = out.send(m);
    };
    match m {
        ClientMsg::Hello { client } => eprintln!("contacts: client {client:?}"),
        ClientMsg::Host { sharing } => {
            let _ = ctx.control.send(Control::Host(sharing));
        }
        ClientMsg::Quit => {
            let _ = ctx.control.send(Control::Quit);
        }
        ClientMsg::Sync => ctx.bus.publish(Event::ContactsSync),
        ClientMsg::List {
            req,
            book,
            group,
            query,
        } => {
            let ix = ix();
            let mut contacts = match &group {
                Some(g) => ix.member_rows(g),
                None => ix.rows(book.as_deref(), &query),
            };
            if group.is_some() && !query.trim().is_empty() {
                let keep = ix.rows(None, &query);
                contacts.retain(|r| keep.iter().any(|k| k.id == r.id));
            }
            send(ServerMsg::Contacts { req, contacts });
        }
        ClientMsg::Get { req, id } => send(ServerMsg::Contact {
            req,
            contact: ix().contact(&id).map(Box::new),
        }),
        ClientMsg::Groups { req } => send(ServerMsg::Groups {
            req,
            groups: ix().groups(),
        }),
        ClientMsg::Complete { req, query, limit } => send(ServerMsg::Completions {
            req,
            items: ix().complete(&query, limit, &ctx.data.used()),
        }),
        ClientMsg::Expand { req, group } => send(ServerMsg::Expanded {
            req,
            expanded: ix().expand(&group),
        }),
        ClientMsg::Lookup { req, addresses } => send(ServerMsg::Found {
            req,
            items: ix().lookup(&addresses),
        }),
        ClientMsg::AddAddress { req, id, address } => {
            write(ctx, out, req, Op::AddAddress { id, address })
        }
        ClientMsg::RemoveAddress { req, id, address } => {
            write(ctx, out, req, Op::RemoveAddress { id, address })
        }
        ClientMsg::Used { addresses } => {
            let _ = ctx.ops.send(Request {
                op: Op::Used(addresses),
                reply: None,
            });
        }
        ClientMsg::Save {
            req,
            id,
            book,
            contact,
        } => write(ctx, out, req, Op::Save { id, book, contact }),
        ClientMsg::Delete { req, id } => write(ctx, out, req, Op::Delete(id)),
        ClientMsg::Duplicates { req } => send(ServerMsg::Duplicates {
            req,
            items: ctx.data.duplicates().to_vec(),
        }),
        ClientMsg::MergePreview { req, ids } => {
            let (preview, error) = match merge::preview(&ix(), &ids) {
                Ok(p) => (Some(Box::new(p)), None),
                Err(e) => (None, Some(e.to_string())),
            };
            send(ServerMsg::MergePreview {
                req,
                preview,
                error,
            })
        }
        ClientMsg::Merge {
            req,
            ids,
            etags,
            choices,
        } => self::merge(ctx, out, pending, req, (ids, etags, choices)),
        ClientMsg::UndoMerge { req, merge } => {
            let undone = pending
                .remove(&merge)
                .is_some_and(|done| !done.swap(true, Ordering::SeqCst));
            send(saved(
                req,
                if undone {
                    Ok(None)
                } else {
                    Err("too_late".into())
                },
            ))
        }
        ClientMsg::NotSame { req, ids } => write(ctx, out, req, Op::NotSame(ids)),
        ClientMsg::PickPhoto { req } => pick(ctx, out, req),
        ClientMsg::SaveGroup {
            req,
            id,
            book,
            name,
            members,
        } => write(
            ctx,
            out,
            req,
            Op::SaveGroup {
                id,
                book,
                name,
                members,
            },
        ),
        ClientMsg::DeleteGroup { req, id } => write(ctx, out, req, Op::DeleteGroup(id)),
        msg @ (ClientMsg::AccountAdd { .. }
        | ClientMsg::AccountTest { .. }
        | ClientMsg::AccountLogin { .. }
        | ClientMsg::AccountAnswer { .. }
        | ClientMsg::AccountCancel { .. }
        | ClientMsg::AccountLogout { .. }
        | ClientMsg::AccountRemove { .. }) => ctx.accounts.send(crate::accounts::Msg::Request {
            msg,
            out: out.clone(),
        }),
    }
}

async fn client(s: UnixStream, ctx: Arc<Ctx>) {
    if ctx.closing.load(Ordering::Relaxed) {
        return;
    }
    ctx.clients.fetch_add(1, Ordering::Relaxed);
    let mut lines = BufReader::new(s.clone()).lines();
    let mut w = s;
    let mut st = ctx.info.clone();
    let mut bye = ctx.bye.clone();
    let mut bus = ctx.bus.subscribe();
    let (out_tx, mut out_rx) = mpsc::unbounded_channel::<ServerMsg>();
    let mut pending = Pending::new();
    let first = format!("{}{}", ctx.hello, state(&st.borrow_and_update()));
    if w.write_all(first.as_bytes()).await.is_ok() {
        loop {
            let out = spectra_rt::select! {
                l = lines.next_line() => match l {
                    Ok(Some(l)) => {
                        if !l.trim().is_empty() {
                            on_line(&l, &ctx, &out_tx, &mut pending);
                        }
                        continue;
                    }
                    _ => break,
                },
                c = st.changed() => match c {
                    Ok(()) => state(&st.borrow_and_update()),
                    Err(_) => break,
                },
                e = bus.recv() => match e {
                    Ok(Event::DataChanged) => line(&ServerMsg::Changed),
                    Ok(_) | Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => break,
                },
                m = out_rx.recv() => match m {
                    Some(m) => line(&m),
                    None => continue,
                },
                b = bye.changed() => match b {
                    Ok(()) if *bye.borrow() => line(&ServerMsg::Bye),
                    _ => continue,
                },
            };
            if w.write_all(out.as_bytes()).await.is_err() {
                break;
            }
        }
    }
    ctx.clients.fetch_sub(1, Ordering::Relaxed);
}
