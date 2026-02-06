//fn main() {
//    println!("Hello, world!");
//}
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    
    // Устанавливаем обработчики
    let ui_weak = ui.as_weak();
    ui.on_increment(move || {
        let ui = ui_weak.unwrap();
        let current = ui.get_counter();
        ui.set_counter(current + 1);
        
        // Точка для отладки
        println!("Incremented to: {}", current + 1);
    });
    
    let ui_weak = ui.as_weak();
    ui.on_decrement(move || {
        let ui = ui_weak.unwrap();
        let current = ui.get_counter();
        ui.set_counter(current - 1);
        
        // Точка для отладки
        println!("Decremented to: {}", current - 1);
    });
    
    ui.run()
}