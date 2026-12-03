fn main() {
    println!(
        "{}",
        serde_json::to_string_pretty(&devunison_platform::hardware::scan())
            .expect("serialize hardware facts")
    );
}
