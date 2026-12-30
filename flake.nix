{
  description = "Logos freenet_node_module: a Freenet node for the modules that need one";

  inputs.logos-module-builder.url = "github:logos-co/logos-module-builder/0.4.0";

  outputs = inputs@{ logos-module-builder, ... }:
    let
      nixpkgs = logos-module-builder.inputs.nixpkgs;
      build = system: args: (logos-module-builder.lib.mkLogosModule args).packages.${system};
    in {
      packages = nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ] (system:
        let
          freenet = import ./freenet.nix { pkgs = nixpkgs.legacyPackages.${system}; };
          module = build system {
            # Only what is built, so that other changes don't rebuild it.
            src = nixpkgs.lib.fileset.toSource {
              root = ./.;
              fileset = nixpkgs.lib.fileset.unions [ ./CMakeLists.txt ./metadata.json ./module.lidl ./rust-lib ];
            };
            configFile = ./metadata.json;
            flakeInputs = inputs;
            # Beside the plugin, where it looks for it. The packager takes what is in lib/. It would rewrite the program
            # if it weren't in its archive, after which it crashes.
            postInstall = ''
              cp ${freenet} $out/lib/freenet.tar.gz
              cp ${./LICENSE-FREENET.md} $out/lib/LICENSE-FREENET.md
            '';
          };
        in
        module // {
          inherit freenet;
          test-caller-lgx = (build system {
            src = ./tests/caller;
            configFile = ./tests/caller/metadata.json;
            flakeInputs = inputs // { freenet_node_module.packages.${system} = module; };
          }).lgx;
        });
    };
}
