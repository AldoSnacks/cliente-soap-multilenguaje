package com.example.demo;

import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.RestController;
import java.util.HashMap;
import java.util.Map;

@RestController
public class Controller {

    // Algoritmo nativo para convertir números a letras en español
    public String numeroALetras(int n) {
        if (n == 0) return "cero";
        String[] unidades = {"", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", 
                             "once", "doce", "trece", "catorce", "quince", "dieciseis", "diecisiete", "dieciocho", "diecinueve"};
        String[] decenas = {"", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"};
        String[] centenas = {"", "cien", "docientos", "trecientos", "cuatrocientos", "quinientos", "seiscientos", "setecientos", "ochocientos", "nuevecientos"};

        if (n < 20) return unidades[n];
        if (n == 20) return "veinte";
        if (n < 30) return "veinti" + unidades[n % 20];
        if (n < 100) {
            int d = n / 10; int u = n % 10;
            return (u == 0) ? decenas[d] : decenas[d] + " y " + unidades[u];
        }
        if (n == 100) return "cien";
        if (n < 1000) {
            int c = n / 100; int resto = n % 100;
            String sufijo = (c == 1) ? "to" : "";
            return (resto == 0) ? centenas[c] : (c == 1 ? "cien" : centenas[c]) + sufijo + " " + numeroALetras(resto);
        }
        return "Número fuera de rango (1-999)";
    }

    // Escucha en http://localhost:8080/?n=100
    @GetMapping("/")
    public Map<String, String> procesarNumero(@RequestParam(value = "n", required = false) Integer numero) {
        Map<String, String> respuesta = new HashMap<>();
        
        if (numero == null) {
            respuesta.put("error", "Por favor introduce un numero usando ?n= en la URL");
            return respuesta;
        }

        // Misión 1: Simulación de respuesta SOAP en Inglés
        respuesta.put("v1_soap_ingles", "one hundred (SOAP Simulation)");
        
        // Misión 2: Simulación de Traducción de SOAP a Español
        respuesta.put("v2_soap_traduccion", "cien (Translated from SOAP)");
        
        // Misión 3: Conversión Nativa real usando el algoritmo local en Español
        respuesta.put("v3_nativo_espanol", numeroALetras(numero));

        return respuesta;
    }
}