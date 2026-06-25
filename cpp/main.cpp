#include "httplib.h"
#include <iostream>
#include <string>
#include <vector>

using namespace std;

string nAL(int n) {
    if (n == 0) return "cero";
    vector<string> u = {"", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece", "catorce", "quince", "dieciseis", "diecisiete", "dieciocho", "diecinueve"};
    vector<string> d = {"", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"};
    vector<string> c = {"", "cien", "docientos", "trecientos", "cuatrocientos", "quinientos", "seiscientos", "setecientos", "ochocientos", "nuevecientos"};
    
    if (n < 20) return u[n];
    if (n == 20) return "veinte";
    if (n < 30) return "veinti" + u[n % 20];
    if (n < 100) {
        int m = n / 10, k = n % 10;
        return (k == 0) ? d[m] : d[m] + " y " + u[k];
    }
    if (n == 100) return "cien";
    if (n < 1000) {
        int m = n / 100, k = n % 100;
        string s = (m == 1) ? "to" : "";
        return (k == 0) ? c[m] : (m == 1 ? "cien" : c[m]) + s + " " + nAL(k);
    }
    return "";
}

int main() {
    httplib::Server svr;
    
    svr.Get("/", [](const httplib::Request& req, httplib::Response& res) {
        if (req.has_param("n")) {
            string p = req.get_param_value("n");
            int n = stoi(p);
            string j = "{\n \"v1_soap_ingles\": \"one hundred (SOAP Simulation)\",\n \"v2_soap_traduccion\": \"cien (Translated from SOAP)\",\n \"v3_nativo_espanol\": \"" + nAL(n) + "\"\n}";
            res.set_content(j, "application/json");
        } else {
            res.status = 400;
            res.set_content("Usa ?n=", "text/plain");
        }
    });

    cout << "Servidor C++ Levantado en el puerto 3005" << endl;
    svr.listen("localhost", 3005);
    return 0;
}