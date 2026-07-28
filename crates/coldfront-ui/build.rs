fn main() {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=styles.css");

    topcoat::tailwind::BuildConfig::new()
        .input("styles.css")
        .render()
        .expect("Cold Front component stylesheet builds");

    topcoat::icon::iconify::BuildConfig::new()
        .icon_set("feather")
        .stage()
        .expect("Cold Front component icons stage");
}
