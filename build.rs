fn main() {
    #[cfg(feature = "cuda")]
    {
        use std::process::Command;
        use std::env;
        use std::path::PathBuf;

        println!("cargo:rerun-if-changed=src/sumcheck/kernel.cu");

        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let ptx_path = out_dir.join("kernel.ptx");

        // Compile kernel.cu to PTX
        let status = Command::new("nvcc")
            .args(&[
                "-ptx",
                "src/sumcheck/kernel.cu",
                "-o",
                ptx_path.to_str().unwrap(),
            ])
            .status()
            .expect("Failed to run nvcc. Is CUDA installed and nvcc in PATH?");

        if !status.success() {
            panic!("nvcc failed to compile kernel.cu");
        }

        // Tell Cargo about the generated PTX file
        println!("cargo:rustc-env=KERNEL_PTX_PATH={}", ptx_path.display());
        println!("cargo:rustc-link-lib=dylib=cudart");
    }
}
