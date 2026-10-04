fn main() {
    let status = kadivox_core::FoundationStatus::running();
    println!("{} foundation shell", status.product_name);
}
