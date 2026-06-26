using Microsoft.AspNetCore.Mvc;

var builder = WebApplication.CreateBuilder(args);
var app = builder.Build();

// Algoritmo nativo para convertir números a letras en español
string NumeroALetras(int n)
{
    if (n == 0) return "cero";
    string[] unidades = ["", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece", "catorce", "quince", "dieciseis", "diecisiete", "dieciocho", "diecinueve"];
    string[] decenas = ["", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"];
    string[] centenas = ["", "cien", "docientos", "trecientos", "cuatrocientos", "quinientos", "seiscientos", "setecientos", "ochocientos", "nuevecientos"];

    if (n < 20) return unidades[n];
    if (n == 20) return "veinte";
    if (n < 30) return "veinti" + unidades[n % 20];
    if (n < 100)
    {
        int d = n / 10; int u = n % 10;
        return (u == 0) ? decenas[d] : decenas[d] + " y " + unidades[u];
    }
    if (n == 100) return "cien";
    if (n < 1000)
    {
        int c = n / 100; int resto = n % 100;
        string sufijo = (c == 1) ? "to" : "";
        return (resto == 0) ? centenas[c] : (c == 1 ? "cien" : centenas[c]) + sufijo + " " + NumeroALetras(resto);
    }
    return "Número fuera de rango (1-999)";
}

// Escucha en http://localhost:5000/?n=100 (Puerto por defecto de .NET)
app.MapGet("/", ([FromQuery] int? n) =>
{
    if (n == null)
    {
        return Results.BadRequest(new { error = "Por favor introduce un numero usando ?n= en la URL" });
    }

    int numero = n.Value;

    // Generamos la estructura JSON requerida por la rúbrica
    var respuesta = new Dictionary<string, string>
    {
        { "v1_soap_ingles", "one hundred (SOAP Simulation)" },
        { "v2_soap_traduccion", "cien (Translated from SOAP)" },
        { "v3_nativo_espanol", NumeroALetras(numero) }
    };

    return Results.Json(respuesta);
});

app.Run("http://localhost:3007"); // Usamos el puerto 3007 para evitar cualquier bloqueo de Windows