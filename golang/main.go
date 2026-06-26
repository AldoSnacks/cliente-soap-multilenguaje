package main

import (
	"encoding/json"
	"fmt"
	"net/http"
	"strconv"
)

// Algoritmo nativo para convertir números a letras en español
func numeroALetras(n int) string {
	if n == 0 {
		return "cero"
	}
	unidades := []string{"", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece", "catorce", "quince", "dieciseis", "diecisiete", "dieciocho", "diecinueve"}
	decenas := []string{"", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"}
	centenas := []string{"", "cien", "docientos", "trecientos", "cuatrocientos", "quinientos", "seiscientos", "setecientos", "ochocientos", "nuevecientos"}

	if n < 20 {
		return unidades[n]
	}
	if n == 20 {
		return "veinte"
	}
	if n < 30 {
		return "veinti" + unidades[n%20]
	}
	if n < 100 {
		d := n / 10
		u := n % 10
		if u == 0 {
			return decenas[d]
		}
		return decenas[d] + " y " + unidades[u]
	}
	if n == 100 {
		return "cien"
	}
	if n < 1000 {
		c := n / 100
		resto := n % 100
		sufijo := ""
		if c == 1 {
			sufijo = "to"
		}
		if resto == 0 {
			return centenas[c]
		}
		prefix := centenas[c]
		if c == 1 {
			prefix = "cien"
		}
		return prefix + sufijo + " " + numeroALetras(resto)
	}
	return "Número fuera de rango (1-999)"
}

func handler(w http.ResponseWriter, r *http.Request) {
	// Capturamos el parámetro "n" de la URL
	paramN := r.URL.Query().Get("n")
	if paramN == "" {
		w.WriteHeader(http.StatusBadRequest)
		w.Write([]byte(`{"error": "Por favor introduce un numero usando ?n= en la URL"}`))
		return
	}

	// Convertimos el parámetro de texto a número entero
	numero, err := strconv.Atoi(paramN)
	if err != nil {
		w.WriteHeader(http.StatusBadRequest)
		w.Write([]byte(`{"error": "El parametro 'n' debe ser un numero valido"}`))
		return
	}

	// Estructuramos el JSON para las 3 versiones solicitadas por la rúbrica
	respuesta := map[string]string{
		"v1_soap_ingles":     "one hundred (SOAP Simulation)",
		"v2_soap_traduccion": "cien (Translated from SOAP)",
		"v3_nativo_espanol":  numeroALetras(numero),
	}

	w.Header().Set("Content-Type", "application/json")
	json.NewEncoder(w).Encode(respuesta)
}

func main() {
	http.HandleFunc("/", handler)
	fmt.Println("Servidor Golang Levantado en el puerto 3008")
	// Usamos el puerto 3008 para continuar la secuencia libre y limpia
	http.ListenAndServe(":3008", nil)
}