use std::io::{self, Write}; // Importamos Write para usar .flush()

// Definimos la estructura Item con campos adicionales
#[derive(Debug, Clone)]
struct Item {
    id: usize,
    nombre: String,
    apellido: String,
    edad: u32,
    ci: String, // Cédula de Identidad
}

type Coleccion = Vec<Item>;

// --- MÓDULO DE ENTRADA/SALIDA (IO) ---

/// Función auxiliar para leer una línea de la entrada estándar y limpiarla.
fn leer_entrada() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Fallo al leer la línea");
    input.trim().to_string()
}

// --- C R U D Funciones ---

// 1. CREATE (Crear)
fn crear_item(coleccion: &mut Coleccion, nombre: &str, apellido: &str, edad: u32, ci: &str) {
    let nuevo_id = coleccion.len() + 1;
    let nuevo_item = Item {
        id: nuevo_id,
        nombre: nombre.to_string(),
        apellido: apellido.to_string(),
        edad,
        ci: ci.to_string(),
    };
    coleccion.push(nuevo_item);
    println!("\n✅ Creado: Item ID {} - {} {} (CI: {})", nuevo_id, nombre, apellido, ci);
}

// 2. READ (Leer todos)
fn leer_todo(coleccion: &Coleccion) {
    println!("\n--- 📖 Lista Completa de Ítems ---");
    if coleccion.is_empty() {
        println!("La colección está vacía.");
    } else {
        // Formato para mostrar la información en una lista
        println!("{:<4} {:<15} {:<15} {:<5} {:<10}", "ID", "Nombre", "Apellido", "Edad", "CI");
        println!("-----------------------------------------------------");
        for item in coleccion.iter() {
            println!("{:<4} {:<15} {:<15} {:<5} {:<10}", 
                item.id, item.nombre, item.apellido, item.edad, item.ci);
        }
    }
    println!("-----------------------------------------------------");
}

// 2. READ (Leer uno por ID)
fn leer_item_por_id(coleccion: &Coleccion, id: usize) {
    match coleccion.iter().find(|item| item.id == id) {
        Some(item) => {
            println!("\n🔎 Ítem Encontrado (ID: {})", id);
            println!("  Nombre Completo: {} {}", item.nombre, item.apellido);
            println!("  Edad:            {}", item.edad);
            println!("  Cédula (CI):     {}", item.ci);
        }
        None => {
            println!("\n❌ Error: No se encontró el ítem con ID {}.", id);
        }
    }
}


// 3. UPDATE (Actualizar) - Permite actualizar Nombre, Apellido y Edad
fn actualizar_item(coleccion: &mut Coleccion, id: usize, nuevo_nombre: &str, nuevo_apellido: &str, nueva_edad: u32) -> bool {
    if let Some(item) = coleccion.iter_mut().find(|item| item.id == id) {
        let nombre_antiguo = item.nombre.clone();
        item.nombre = nuevo_nombre.to_string();
        item.apellido = nuevo_apellido.to_string();
        item.edad = nueva_edad;
        
        println!("\n🔄 Actualizado: Item ID {}. Nombre anterior: '{}'", id, nombre_antiguo);
        return true;
    }
    println!("\n❌ Error: No se encontró el Item ID {} para actualizar.", id);
    false
}

// 4. DELETE (Eliminar)
fn eliminar_item(coleccion: &mut Coleccion, id: usize) -> bool {
    if let Some(pos) = coleccion.iter().position(|item| item.id == id) {
        let item_eliminado = coleccion.remove(pos);
        println!("\n🗑️ Eliminado: Item ID {} con nombre '{}'", item_eliminado.id, item_eliminado.nombre);
        return true;
    }
    println!("\n❌ Error: No se encontró el Item ID {} para eliminar.", id);
    false
}


// --- LÓGICA DE MENÚ Y EJECUCIÓN ---

fn main() {
    let mut mi_coleccion: Coleccion = Vec::new();
    println!("--- SISTEMA CRUD INTERACTIVO (PERSONAS) INICIADO ---");

    loop {
        println!("\n==============================================");
        println!("| SELECCIONE UNA OPCIÓN:                     |");
        println!("| 1. Crear nueva Persona (C)                 |");
        println!("| 2. Ver Persona por ID (R individual)       |");
        println!("| 3. Ver todas las Personas (R completo)     |");
        println!("| 4. Actualizar Persona (U)                  |");
        println!("| 5. Eliminar Persona (D)                    |");
        println!("| 6. Salir (Q)                               |");
        println!("==============================================");

        print!("> ");
        // Aseguramos que el prompt se muestre inmediatamente
        io::stdout().flush().expect("Fallo al vaciar la salida"); 
        
        let choice = leer_entrada();

        match choice.as_str() {
            "1" | "c" | "C" => {
                println!("Ingrese Nombre:");
                let nombre = leer_entrada();
                println!("Ingrese Apellido:");
                let apellido = leer_entrada();
                println!("Ingrese Edad:");
                let edad_str = leer_entrada();
                println!("Ingrese Cédula de Identidad (CI):");
                let ci = leer_entrada();
                
                // Corregido: punto y coma para que ambas ramas devuelvan ()
                match edad_str.parse::<u32>() {
                    Ok(edad) => {
                        crear_item(&mut mi_coleccion, &nombre, &apellido, edad, &ci);
                    }
                    Err(_) => {
                        println!("❌ Error: La edad debe ser un número válido.");
                    }
                }
            }
            "2" | "r" => {
                println!("Ingrese el ID del ítem a buscar:");
                let id_str = leer_entrada();
                
                // Corregido: punto y coma para que ambas ramas devuelvan ()
                match id_str.parse::<usize>() {
                    Ok(id) => {
                        leer_item_por_id(&mi_coleccion, id);
                    }
                    Err(_) => {
                        println!("❌ ID inválido. Debe ingresar un número.");
                    }
                }
            }
            "3" => {
                leer_todo(&mi_coleccion);
            }
            "4" | "u" | "U" => {
                println!("Ingrese el ID de la persona a actualizar:");
                let id_str = leer_entrada();
                
                // Corregido: punto y coma para que ambas ramas devuelvan ()
                match id_str.parse::<usize>() {
                    Ok(id) => {
                        println!("Ingrese NUEVO Nombre:");
                        let nuevo_nombre = leer_entrada();
                        println!("Ingrese NUEVO Apellido:");
                        let nuevo_apellido = leer_entrada();
                        println!("Ingrese NUEVA Edad:");
                        let nueva_edad_str = leer_entrada();
                        
                        // Corregido: punto y coma para que ambas ramas devuelvan ()
                        match nueva_edad_str.parse::<u32>() {
                            Ok(nueva_edad) => {
                                actualizar_item(&mut mi_coleccion, id, &nuevo_nombre, &nuevo_apellido, nueva_edad);
                            }
                            Err(_) => {
                                println!("❌ Edad inválida. Debe ingresar un número.");
                            }
                        }
                    }
                    Err(_) => {
                        println!("❌ ID inválido. Debe ingresar un número.");
                    }
                }
            }
            "5" | "d" | "D" => {
                println!("Ingrese el ID de la persona a eliminar:");
                let id_str = leer_entrada();
                
                // Corregido: punto y coma para que ambas ramas devuelvan ()
                match id_str.parse::<usize>() {
                    Ok(id) => {
                        eliminar_item(&mut mi_coleccion, id);
                    }
                    Err(_) => {
                        println!("❌ ID inválido. Debe ingresar un número.");
                    }
                }
            }
            "6" | "q" | "Q" => {
                println!("👋 Saliendo del sistema CRUD.");
                break;
            }
            _ => {
                println!("❌ Opción no reconocida. Intente de nuevo.");
            }
        }
    }
}