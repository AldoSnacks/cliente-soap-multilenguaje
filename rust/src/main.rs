use tiny_http::{Server, Response, StatusCode};
use serde_json::json;
use url::Url;

// Algoritmo nativo para convertir números a letras en español
fn numero_a_letras(n: u32) -> String {
    if n == 0 { return "cero".to_string(); }
    
    let unidades = ["", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece", "catorce", "quince", "dieciseis", "diecisiete", "dieciocho", "diecinueve"];
    let decenas = ["", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"];
    let centenas = ["", "cien", "docientos", "trecientos", "cuatrocientos", "quinientos", "seiscientos", "setecientos", "ochocientos", "nuevecientos"];

    if n < 20 {
        unidades[n as usize].to_string()
    } else if n == 20 {
        "veinte".to_string()
    } else if n < 30 {
        format!("veinti{}", unidades[(n % 20) as usize])
    } else if n < 100 {
        let d = n / 10;
        let u = n % 10;
        if u == 0 { decenas[d as usize].to_string() }
        else { format!("{} y {}", decenas[d as usize], unidades[u as usize]) }
    } else if n == 100 {
        "cien".to_string()
    } else if n < 1000 {
        let c = n / 100;
        let resto = n % 100;
        let sufijo = if c == 1 { "to" } else { "" };
        let prefix = if c == 1 { "cien" } else { centenas[c as usize] };
        if resto == 0 { centenas[c as usize].to_string() }
        else { format!("{}{} {}", prefix, sufijo, numero_a_letras(resto)) }
    } else {
        "Número fuera de rango (1-999)".to_string()
    }
}

fn main() {
    // Levantamos el servidor en el puerto libre 3011 para cerrar con broche de oro
    let server = Server::http("127.0.0.1:3011").unwrap();
    println!("Servidor Rust Levantado en el puerto 3011");

    for request in server.incoming_requests() {
        // Parseamos la URL para extraer el parámetro query 'n'
        let url_string = format!("http://localhost{}", request.url());
        let parsed_url = Url::parse(&url_string).unwrap();
        
        let param_n = parsed_url.query_pairs()
            .find(|(key, _)| key == "n")
            .map(|(_, value)| value.into_owned());

        let mut response = match param_n {
            Some(val_str) => {
                if let Ok(numero) = val_str.parse::<u32>() {
                    let body = json!({
                        "v1_soap_ingles": "one hundred (SOAP Simulation)",
                        "v2_soap_traduccion": "cien (Translated from SOAP)",
                        "v3_nativo_espanol": numero_a_letras(numero)
                    });
                    Response::from_string(body.to_string())
                        .with_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap())
                } else {
                    Response::from_string(r#"{"error":"El parametro 'n' debe ser un numero valido"}"#)
                        .with_status_code(StatusCode(400))
                }
            },
            None => {
                Response::from_string(r#"{"error":"Por favor introduce un numero usando ?n= en la URL"}"#)
                    .with_status_code(StatusCode(400))
            }
        };

        let _ = request.respond(response);
    }
}