{
  pkgs,
  buildInputs,
  nativeBuildInputs,
}: {
  default = pkgs.mkShell {
    inherit buildInputs nativeBuildInputs;

    packages = with pkgs; [
      just
      cargo-watch
      cargo-nextest
    ];
  };
}
