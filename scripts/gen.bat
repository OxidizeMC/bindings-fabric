@echo off

@REM goto FAPI

:FL
echo Generate bindings for 'bindings-fabric-loader'
pushd bindings-fabric-loader
echo   - Generate bindings
..\scripts\java-spaghetti-gen.exe generate --config java-spaghetti.yaml > java-spaghetti-output.txt
echo   - Separate bindings
form --input full-bindings.rs --outdir src >nul 2>nul
echo   - Format bindings
cargo fmt -- --config-path ..\rustfmt.toml
echo   - `cargo check`
cargo check >cargo-check.txt 2>&1
echo Done!
echo.
popd

:FAPI
echo Generate bindings for 'bindings-fabric-api'
pushd bindings-fabric-api
echo   - Generate bindings
..\scripts\java-spaghetti-gen.exe generate --config java-spaghetti.yaml > java-spaghetti-output.txt
echo   - Separate bindings
form --input full-bindings.rs --outdir src >nul 2>nul
move /y src\net\fabricmc\fabric\api\object\builder\v1\block\r#type.rs src\net\fabricmc\fabric\api\object\builder\v1\block\type.rs >nul
echo   - Format bindings
cargo fmt -- --config-path ..\rustfmt.toml
echo   - `cargo check`
cargo check >cargo-check.txt 2>&1
echo Done!
echo.
popd
