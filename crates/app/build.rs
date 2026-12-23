fn main() {
    println!("cargo:rerun-if-changed=assets/financeflow.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/financeflow.ico").set("ProductName", "FinanceFlow").set("FileDescription", "FinanceFlow");
        res.compile().expect("ícone do executável");
    }
}
