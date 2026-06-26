require 'webrick'
require 'json'

# Algoritmo nativo para convertir números a letras en español
def numero_a_letras(n)
  return "cero" if n == 0
  
  unidades = ["", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve", "diez", "once", "doce", "trece", "catorce", "quince", "dieciseis", "diecisiete", "dieciocho", "diecinueve"]
  decenas = ["", "", "", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"]
  centenas = ["", "cien", "docientos", "trecientos", "cuatrocientos", "quinientos", "seiscientos", "setecientos", "ochocientos", "nuevecientos"]

  if n < 20
    return unidades[n]
  elsif n == 20
    return "veinte"
  elsif n < 30
    return "veinti" + unidades[n % 20]
  elsif n < 100
    d = n / 10
    u = n % 10
    return u == 0 ? decenas[d] : "#{decenas[d]} y #{unidades[u]}"
  elsif n == 100
    return "cien"
  elsif n < 1000
    c = n / 100
    resto = n % 100
    sufijo = (c == 1) ? "to" : ""
    prefix = (c == 1) ? "cien" : centenas[c]
    return resto == 0 ? centenas[c] : "#{prefix}#{sufijo} #{numero_a_letras(resto)}"
  end
  "Número fuera de rango (1-999)"
end

# Configuramos el servidor en el puerto libre 3009 para continuar la secuencia poli-glota limpia
server = WEBrick::HTTPServer.new(Port: 3009)

server.mount_proc '/' do |req, res|
  # Capturamos el parámetro "n" de la URL (?n=100)
  param_n = req.query['n']
  
  if param_n.nil? || param_n.empty?
    res.status = 400
    res.content_type = 'application/json'
    res.body = { error: "Por favor introduce un numero usando ?n= en la URL" }.to_json
  else
    numero = param_n.to_i
    
    # Estructuramos la respuesta JSON oficial de tu caso de estudio
    respuesta = {
      v1_soap_ingles: "one hundred (SOAP Simulation)",
      v2_soap_traduccion: "cien (Translated from SOAP)",
      v3_nativo_espanol: numero_a_letras(numero)
    }
    
    res.status = 200
    res.content_type = 'application/json'
    res.body = respuesta.to_json
  end
end

puts "Servidor Ruby Levantado en el puerto 3009"
trap('INT') { server.shutdown }
server.start