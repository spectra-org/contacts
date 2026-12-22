{inputs, ...}: {
    imports = [inputs.treefmt-nix.flakeModule];
    # Every formatter setting lives here, none in per-tool files.
    perSystem = {
        treefmt = {
            flakeCheck = true;
            settings.global.on-unmatched = "info";
            settings.global.excludes = [
                # The design canvas' own files, copied verbatim.
                "docs/designs/mockups/*"
                "*.lock"
                "*.md"
                "*.html"
                "*.svg"
                "LICENSE"
                ".envrc"
                ".gitignore"
            ];
            programs = {
                rustfmt = {
                    enable = true;
                    edition = "2024";
                };
                alejandra = {
                    enable = true;
                    settings.indentation = "FourSpaces";
                };
                qmlformat = {
                    enable = true;
                    includes = ["*.qml" "*.js"];
                };
                shfmt = {
                    enable = true;
                    indent_size = 4;
                    simplify = true;
                };
                taplo.enable = true;
                prettier = {
                    enable = true;
                    settings.tabWidth = 4;
                    includes = ["*.json" "*.yml" "*.yaml"];
                };
            };
        };
    };
}
