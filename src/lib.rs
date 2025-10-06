use serde::{Deserialize, Serialize};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[derive(Serialize, Deserialize, Debug)]
pub struct MultiplyResult {
    pub result: i32,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PokemonResult {
    pub pokemon_id: i32,
    pub name: String,
    pub height: i32,
    pub weight: i32,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PokemonApiResponse {
    pub id: i32,
    pub name: String,
    pub height: i32,
    pub weight: i32,
    pub types: Vec<PokemonType>,
    pub abilities: Vec<PokemonAbility>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PokemonType {
    pub slot: i32,
    #[serde(rename = "type")]
    pub type_info: TypeInfo,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct TypeInfo {
    pub name: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PokemonAbility {
    pub slot: i32,
    pub ability: AbilityInfo,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AbilityInfo {
    pub name: String,
    pub url: String,
}

/// Función principal que multiplica un número por 2 y devuelve el resultado con un mensaje
pub fn multiply_by_two(number: i32) -> MultiplyResult {
    let result = number * 2;
    let message = format!("El resultado es {}, gracias!", result);
    
    MultiplyResult {
        result,
        message,
    }
}

/// Función principal que obtiene información de un Pokémon por su ID (iOS/native)
#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
pub async fn get_pokemon_info(pokemon_id: i32) -> Result<PokemonResult, String> {
    let url = format!("https://pokeapi.co/api/v2/pokemon/{}", pokemon_id);
    
    let client = reqwest::Client::new();
    let response = client.get(&url).send().await
        .map_err(|e| format!("Error haciendo request: {}", e))?;
    
    if !response.status().is_success() {
        return Err(format!("Pokémon con ID {} no encontrado", pokemon_id));
    }
    
    let pokemon_data: PokemonApiResponse = response.json().await
        .map_err(|e| format!("Error parseando JSON: {}", e))?;
    
    let types_str = pokemon_data.types
        .iter()
        .map(|t| t.type_info.name.clone())
        .collect::<Vec<String>>()
        .join(", ");
    
    let message = format!(
        "¡Encontré a {}! Es un Pokémon tipo {} con altura {} y peso {}. ¡Gracias por usar PokeSDK!",
        pokemon_data.name,
        types_str,
        pokemon_data.height,
        pokemon_data.weight
    );
    
    Ok(PokemonResult {
        pokemon_id: pokemon_data.id,
        name: pokemon_data.name,
        height: pokemon_data.height,
        weight: pokemon_data.weight,
        message,
    })
}

/// Función para WebAssembly (versión usando fetch nativo)
#[cfg(target_arch = "wasm32")]
pub async fn get_pokemon_info(pokemon_id: i32) -> Result<PokemonResult, String> {
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{Request, RequestInit, RequestMode, Response};
    use js_sys::Promise;
    
    let url = format!("https://pokeapi.co/api/v2/pokemon/{}", pokemon_id);
    
    let mut opts = RequestInit::new();
    opts.method("GET");
    opts.mode(RequestMode::Cors);
    
    let request = Request::new_with_str_and_init(&url, &opts)
        .map_err(|e| format!("Error creando request: {:?}", e))?;
    
    let window = web_sys::window().unwrap();
    let resp_value = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|e| format!("Error en fetch: {:?}", e))?;
    
    let resp: Response = resp_value.dyn_into()
        .map_err(|e| format!("Error convirtiendo response: {:?}", e))?;
    
    if !resp.ok() {
        return Err(format!("Pokémon con ID {} no encontrado", pokemon_id));
    }
    
    let text_promise = resp.text().map_err(|e| format!("Error obteniendo text: {:?}", e))?;
    let text = JsFuture::from(text_promise)
        .await
        .map_err(|e| format!("Error esperando text: {:?}", e))?;
    
    let text_str = text.as_string().unwrap();
    let pokemon_data: PokemonApiResponse = serde_json::from_str(&text_str)
        .map_err(|e| format!("Error parseando JSON: {}", e))?;
    
    let types_str = pokemon_data.types
        .iter()
        .map(|t| t.type_info.name.clone())
        .collect::<Vec<String>>()
        .join(", ");
    
    let message = format!(
        "¡Encontré a {}! Es un Pokémon tipo {} con altura {} y peso {}. ¡Gracias por usar PokeSDK!",
        pokemon_data.name,
        types_str,
        pokemon_data.height,
        pokemon_data.weight
    );
    
    Ok(PokemonResult {
        pokemon_id: pokemon_data.id,
        name: pokemon_data.name,
        height: pokemon_data.height,
        weight: pokemon_data.weight,
        message,
    })
}

// Exposición para WebAssembly
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn multiply_by_two_wasm(number: i32) -> String {
    let result = multiply_by_two(number);
    serde_json::to_string(&result).unwrap_or_else(|_| "Error serializando resultado".to_string())
}

// Exposición para WebAssembly - Función Pokémon
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn get_pokemon_info_wasm(pokemon_id: i32) -> String {
    match get_pokemon_info(pokemon_id).await {
        Ok(result) => serde_json::to_string(&result).unwrap_or_else(|_| "Error serializando resultado".to_string()),
        Err(error) => serde_json::to_string(&format!("Error: {}", error)).unwrap_or_else(|_| "Error serializando error".to_string()),
    }
}

// Exposición para Android (JNI)
#[cfg(target_os = "android")]
use jni::{JNIEnv, objects::{JClass, JString}, sys::jint};

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_poke_1sdk_PokeSDK_multiplyByTwo<'a>(
    env: JNIEnv<'a>,
    _class: JClass<'a>,
    number: jint,
) -> JString<'a> {
    let result = multiply_by_two(number);
    env.new_string(&result.message).expect("Error creando string JNI")
}

// Función síncrona para Android usando ureq
#[cfg(target_os = "android")]
fn get_pokemon_info_sync(pokemon_id: i32) -> Result<PokemonResult, String> {
    let url = format!("https://pokeapi.co/api/v2/pokemon/{}", pokemon_id);
    
    // Configurar timeout y headers
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("PokeSDK-Android/1.0")
        .build();
    
    let response = agent.get(&url)
        .call()
        .map_err(|e| {
            let error_msg = format!("Error haciendo request a {}: {}", url, e);
            
            // Proporcionar información más específica según el tipo de error
            if error_msg.contains("Dns Failed") || error_msg.contains("No address associated with hostname") {
                format!("{} - Verifica tu conexión a internet y que el dispositivo pueda resolver DNS", error_msg)
            } else if error_msg.contains("timeout") {
                format!("{} - La petición tardó demasiado. Verifica tu conexión", error_msg)
            } else {
                error_msg
            }
        })?;
    
    if response.status() != 200 {
        return Err(format!("Pokémon con ID {} no encontrado (status: {})", pokemon_id, response.status()));
    }
    
    let text = response.into_string()
        .map_err(|e| format!("Error leyendo respuesta: {}", e))?;
    
    let pokemon_data: PokemonApiResponse = serde_json::from_str(&text)
        .map_err(|e| format!("Error parseando JSON: {}", e))?;
    
    let types_str = pokemon_data.types
        .iter()
        .map(|t| t.type_info.name.clone())
        .collect::<Vec<String>>()
        .join(", ");
    
    let message = format!(
        "¡Encontré a {}! Es un Pokémon tipo {} con altura {} y peso {}. ¡Gracias por usar PokeSDK!",
        pokemon_data.name,
        types_str,
        pokemon_data.height,
        pokemon_data.weight
    );
    
    Ok(PokemonResult {
        pokemon_id: pokemon_data.id,
        name: pokemon_data.name,
        height: pokemon_data.height,
        weight: pokemon_data.weight,
        message,
    })
}

// Función alternativa que intenta con IP directa si DNS falla
#[cfg(target_os = "android")]
fn get_pokemon_info_with_fallback(pokemon_id: i32) -> Result<PokemonResult, String> {
    // Primero intentar con el dominio normal
    match get_pokemon_info_sync(pokemon_id) {
        Ok(result) => Ok(result),
        Err(error) => {
            // Si falla por DNS, intentar con IP directa
            if error.contains("Dns Failed") || error.contains("No address associated with hostname") {
                let ip_url = format!("https://104.21.76.139/api/v2/pokemon/{}", pokemon_id);
                
                let agent = ureq::AgentBuilder::new()
                    .timeout(std::time::Duration::from_secs(30))
                    .user_agent("PokeSDK-Android/1.0")
                    .build();
                
                let response = agent.get(&ip_url)
                    .set("Host", "pokeapi.co") // Importante: mantener el header Host
                    .call()
                    .map_err(|e| format!("Error con IP directa: {} - Error original: {}", e, error))?;
                
                if response.status() != 200 {
                    return Err(format!("Pokémon con ID {} no encontrado (status: {}) - Error DNS original: {}", 
                        pokemon_id, response.status(), error));
                }
                
                let text = response.into_string()
                    .map_err(|e| format!("Error leyendo respuesta de IP: {}", e))?;
                
                let pokemon_data: PokemonApiResponse = serde_json::from_str(&text)
                    .map_err(|e| format!("Error parseando JSON de IP: {}", e))?;
                
                let types_str = pokemon_data.types
                    .iter()
                    .map(|t| t.type_info.name.clone())
                    .collect::<Vec<String>>()
                    .join(", ");
                
                let message = format!(
                    "¡Encontré a {}! Es un Pokémon tipo {} con altura {} y peso {}. ¡Gracias por usar PokeSDK! (conectado via IP directa)",
                    pokemon_data.name,
                    types_str,
                    pokemon_data.height,
                    pokemon_data.weight
                );
                
                Ok(PokemonResult {
                    pokemon_id: pokemon_data.id,
                    name: pokemon_data.name,
                    height: pokemon_data.height,
                    weight: pokemon_data.weight,
                    message,
                })
            } else {
                // Si no es un error de DNS, devolver el error original
                Err(error)
            }
        }
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_poke_1sdk_PokeSDK_getPokemonInfo<'a>(
    env: JNIEnv<'a>,
    _class: JClass<'a>,
    pokemon_id: jint,
) -> JString<'a> {
    match get_pokemon_info_with_fallback(pokemon_id) {
        Ok(result) => {
            env.new_string(&result.message).expect("Error creando string JNI")
        },
        Err(error) => {
            let error_msg = format!("Error obteniendo Pokémon: {}", error);
            env.new_string(&error_msg).expect("Error creando string JNI")
        }
    }
}

// Exposición para iOS (C interop)
#[cfg(target_os = "ios")]
use std::ffi::{CStr, CString};
#[cfg(target_os = "ios")]
use std::os::raw::c_char;

#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn multiply_by_two_ios(number: i32) -> *mut c_char {
    let result = multiply_by_two(number);
    CString::new(result.message).unwrap().into_raw()
}

// Función síncrona para iOS usando Tokio
#[cfg(target_os = "ios")]
fn get_pokemon_info_sync(pokemon_id: i32) -> Result<PokemonResult, String> {
    let rt = tokio::runtime::Runtime::new().map_err(|e| format!("Error creando runtime: {}", e))?;
    rt.block_on(get_pokemon_info(pokemon_id))
}

#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn get_pokemon_info_ios(pokemon_id: i32) -> *mut c_char {
    match get_pokemon_info_sync(pokemon_id) {
        Ok(result) => CString::new(result.message).unwrap().into_raw(),
        Err(error) => {
            let error_msg = format!("Error obteniendo Pokémon: {}", error);
            CString::new(error_msg).unwrap().into_raw()
        }
    }
}

#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn free_string(s: *mut c_char) {
    unsafe {
        if !s.is_null() {
            CString::from_raw(s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiply_by_two() {
        let result = multiply_by_two(5);
        assert_eq!(result.result, 10);
        assert_eq!(result.message, "El resultado es 10, gracias!");
    }

    #[test]
    fn test_multiply_by_two_zero() {
        let result = multiply_by_two(0);
        assert_eq!(result.result, 0);
        assert_eq!(result.message, "El resultado es 0, gracias!");
    }

    #[test]
    fn test_multiply_by_two_negative() {
        let result = multiply_by_two(-3);
        assert_eq!(result.result, -6);
        assert_eq!(result.message, "El resultado es -6, gracias!");
    }

    #[tokio::test]
    async fn test_get_pokemon_info_pikachu() {
        // Test con Pikachu (ID 25)
        let result = get_pokemon_info(25).await;
        assert!(result.is_ok());
        
        let pokemon = result.unwrap();
        assert_eq!(pokemon.pokemon_id, 25);
        assert_eq!(pokemon.name, "pikachu");
        assert!(pokemon.height > 0);
        assert!(pokemon.weight > 0);
        assert!(pokemon.message.contains("pikachu"));
        assert!(pokemon.message.contains("electric"));
    }

    #[tokio::test]
    async fn test_get_pokemon_info_invalid_id() {
        // Test con ID inválido
        let result = get_pokemon_info(99999).await;
        assert!(result.is_err());
        
        let error = result.unwrap_err();
        assert!(error.contains("no encontrado"));
    }

    #[tokio::test]
    async fn test_get_pokemon_info_bulbasaur() {
        // Test con Bulbasaur (ID 1)
        let result = get_pokemon_info(1).await;
        assert!(result.is_ok());
        
        let pokemon = result.unwrap();
        assert_eq!(pokemon.pokemon_id, 1);
        assert_eq!(pokemon.name, "bulbasaur");
        assert!(pokemon.message.contains("bulbasaur"));
    }
}
