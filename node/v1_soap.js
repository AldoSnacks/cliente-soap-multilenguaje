import express from 'express';
import soap from 'soap';

const app = express();
const urlWsdl = 'https://www.dataaccess.com/webservicesserver/NumberConversion.wso?WSDL';

app.get('/', (req, res) => {
    const num = req.query.n;
    if (!num) return res.status(400).send('Por favor introduce un numero usando ?n= en la URL');

    soap.createClient(urlWsdl, (err, client) => {
        if (err) return res.status(500).send('Error conectando al servicio SOAP');

        client.NumberToWords({ ubiNum: parseInt(num) }, (err, result) => {
            if (err) return res.status(500).send('Error en la petición SOAP');
            res.send(`Resultado (Ingles): ${result.NumberToWordsResult}`);
        });
    });
});

app.listen(3000, () => console.log('Servidor V1 SOAP (Inglés) corriendo en http://localhost:3000'));