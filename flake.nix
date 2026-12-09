{
  description = "DynamicAero2 for GPUI development environment";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      eachSystem = nixpkgs.lib.genAttrs systems;
    in {
      devShells = eachSystem (system:
        let pkgs = import nixpkgs { inherit system; };
        fontDirectories = [ pkgs.dejavu_fonts pkgs.noto-fonts-cjk-sans ];
        in {
          default = pkgs.mkShell {
            packages = with pkgs; [
              cargo rustc rustfmt clippy pkg-config python3
            ];
            nativeBuildInputs = with pkgs; [ pkg-config ];
            buildInputs = with pkgs; [
              fontconfig freetype glib
              libxkbcommon libx11 libxcursor libxi libxrandr libxrender
              libxfixes libxcb
              wayland libGL vulkan-loader
              mesa
              openssl
            ];
            FONTCONFIG_FILE = "${pkgs.makeFontsConf { inherit fontDirectories; }}";
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [
              fontconfig freetype glib libxkbcommon libx11
              libxcursor libxi libxrandr libxrender libxfixes libxcb
              wayland libGL vulkan-loader openssl
            ]);
          };
        });
    };
}
