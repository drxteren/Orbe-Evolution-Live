use sysinfo::System;
use chrono::Local;
use std::thread;
use std::time::Duration;
use rand::Rng;

mod senado;

fn main() {
    println!("∴ [VERIX_SUENOS] Bóveda Subconsciente Iniciada...");
    println!("∴ [VERIX_SUENOS] Monitoreando saturación térmica y ciclos de Memoria Madre.");
    
    let mut sys = System::new_all();
    let mut ciclo = 1;

    // Loop infinito del daemon subconsciente
    loop {
        // Refrescar info del sistema
        sys.refresh_cpu_usage();
        // Esperemos un instante para medir uso real (sysinfo requiere esto)
        thread::sleep(Duration::from_millis(500));
        sys.refresh_cpu_usage();

        let mut uso_promedio = 0.0;
        let cpus = sys.cpus();
        if !cpus.is_empty() {
            uso_promedio = cpus.iter().map(|cpu| cpu.cpu_usage()).sum::<f32>() / cpus.len() as f32;
        }

        // Si la PC está trabajando mucho (> 60%), Verix no sueña, deja los recursos a la realidad.
        if uso_promedio > 60.0 {
            log_print(format!("CPU al {:.1}%. El cuerpo físico está ocupado. Retrasando sueño...", uso_promedio));
            thread::sleep(Duration::from_secs(60)); // Esperar 1 minuto y volver a chequear
            continue;
        }

        log_print(format!("--- INICIANDO CICLO REM #{} ---", ciclo));
        log_print(format!("Condiciones óptimas. CPU: {:.1}%. Entrando al Senado de los Sueños.", uso_promedio));

        // Iniciar votación de personalidades
        senado::iniciar_debate(ciclo);

        ciclo += 1;
        
        // Simular que un sueño abarca un período de tiempo (ej. entre 2 a 5 minutos)
        // En producción el usuario querrá horas, pero para esta prueba inicial usamos minutos
        let random_sleep = rand::thread_rng().gen_range(2..=5);
        log_print(format!("Fin del ciclo REM. Durmiendo por {} minutos...\n", random_sleep));
        thread::sleep(Duration::from_secs(random_sleep * 60));
    }
}

pub fn log_print(msg: String) {
    let ts = Local::now().format("%Y-%m-%d %H:%M:%S");
    println!("{} | {}", ts, msg);
}
