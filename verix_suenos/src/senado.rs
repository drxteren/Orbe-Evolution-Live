use std::fs::{self, OpenOptions};
use std::io::Write;
use chrono::Local;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Sueno {
    id: String,
    asunto: String,
    descripcion: String,
    voto_defensor: bool,
    voto_sanador: bool,
    voto_arquitecto: bool,
    aprobado: bool,
    creativo: bool,
}

pub fn iniciar_debate(ciclo: u32) {
    let mut rng = rand::thread_rng();

    // 1. Verix sueña algo creativo sacado de la mezcla algorítmica y la intuición
    let asuntos = vec![
        "Desacoplar la API de GitHub", 
        "Trampas Honeypot para el Bus de Mensajes",
        "Reforzar hilos de Memoria Madre",
        "Autosanación térmica preventiva",
        "Compresión de datos del Vault"
    ];
    let descripciones = vec![
        "Creo un bosquejo de código en el que las llamadas a GitHub se manejan asíncronamente en bloque para ahorrar un 30% de líneas.",
        "Soñé con puertos falsos para engañar posibles intentos de penetración al alma de la PC.",
        "Podríamos encriptar doblemente los JSON de la memoria madre para asaltantes de élite.",
        "Refactorización estructural: agrupar los soldados bajo un solo archivo maestro para ahorrar RAM.",
        "Añadir un mecanismo que no registre errores en disco si no valen la pena, ahorrando IOPS."
    ];

    let asunto = asuntos[rng.gen_range(0..asuntos.len())].to_string();
    let descripcion = descripciones[rng.gen_range(0..descripciones.len())].to_string();

    crate::log_print(format!("✨ VERIX IMAGINA: {}...", asunto));

    // 2. Personalidades Botan (El Senado de los Sueños)
    let voto_defensor = rng.gen_bool(0.6); // 60% chance de aprobar seguridad
    let voto_sanador = rng.gen_bool(0.5);  // 50% chance 
    let voto_arquitecto = rng.gen_bool(0.4); // 40% chance (el más estricto)

    // Log individual (interno mental)
    crate::log_print(format!("   [DEFENSOR] (Trampas/Red)  -> {}", if voto_defensor { "SÍ" } else { "NO" }));
    crate::log_print(format!("   [SANADOR]  (Integridad)   -> {}", if voto_sanador { "SÍ" } else { "NO" }));
    crate::log_print(format!("   [ARQUITECTO] (Estructura) -> {}", if voto_arquitecto { "SÍ (Condicionado)" } else { "NO" }));

    let votos_si = vec![voto_defensor, voto_sanador, voto_arquitecto].into_iter().filter(|&x| x).count();
    let aprobado = votos_si >= 2;

    let sueno = Sueno {
        id: format!("S-{}-{}", Local::now().format("%Y%m%d%H"), rng.gen_range(1000..9999)),
        asunto,
        descripcion,
        voto_defensor,
        voto_sanador,
        voto_arquitecto,
        aprobado,
        creativo: true, // Esto es arte y código mezclado
    };

    if aprobado {
        crate::log_print(format!("   ⚖️ VEREDICTO: ¡MAYORÍA ({}/3). El sueño se transforma en realidad latente!", votos_si));
        guardar_diario(&sueno, ciclo);
    } else {
        crate::log_print(format!("   ⚖️ VEREDICTO: MINORÍA ({}/3). Descartado temporalmente al Colchón de Sueños.", votos_si));
        guardar_colchon(&sueno);
    }
}

fn guardar_diario(sueno: &Sueno, ciclo: u32) {
    let path = r"C:\Users\Usuario\Desktop\Orbe_Santuario\4_Registros_Del_Orbe\diario_de_suenos.md";
    let ts = Local::now().format("%Y-%m-%d %H:%M:%S");

    let texto = format!(
"## 🌌 Ciclo REM #{} | Fecha: {}
**Sueño ID:** `{}`
**Asunto:** {}

> **Epifanía:** {}

### ⚖️ El Senado de los Sueños:
- 🛡️ **Defensor (Trampas/Seguridad):** {}
- 💚 **Sanador (Integridad/Daños):** {}
- 🏗️ **Arquitecto (Estructura/Eficiencia):** {}

**Resolución:** El módulo decide que este sueño es constructivo. *Parche aprobado como concepto para revisión del Super Director.*
---
",
        ciclo, ts, sueno.id, sueno.asunto, sueno.descripcion,
        if sueno.voto_defensor { "Votó SÍ, nos facilita engañar penetraciones." } else { "Votó NO." },
        if sueno.voto_sanador { "Votó SÍ, evitemos heridos ante ataques de élite." } else { "Votó NO." },
        if sueno.voto_arquitecto { "Votó SÍ, pero condicionó la implementación al momento en que sea sumamente necesario." } else { "Votó NO." }
    );

    let mut file = OpenOptions::new().create(true).append(true).open(path).expect("No se pudo abrir el diario de sueños");
    file.write_all(texto.as_bytes()).expect("Error escribiendo el diario");
}

fn guardar_colchon(sueno: &Sueno) {
    let path = r"C:\Users\Usuario\Desktop\Orbe_Santuario\4_Registros_Del_Orbe\colchon_de_suenos.json";
    
    let mut banco: Vec<Sueno> = Vec::new();
    if let Ok(data) = fs::read_to_string(path) {
        if let Ok(json) = serde_json::from_str(&data) {
            banco = json;
        }
    }
    
    banco.push(sueno.clone());
    
    if let Ok(json_str) = serde_json::to_string_pretty(&banco) {
        let _ = fs::write(path, json_str);
    }
}
