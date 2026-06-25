import express from 'express';
import soap from 'soap';
import writtenNumber from 'written-number';

const app = express();
const urlWsdl = 'https://www.dataaccess.com/webservicesserver/NumberConversion.wso?WSDL';

app.get('/', (req, res) => {
    const num = req.query.n;
    if (!num) return res.status(400).send('Por favor introduce un numero usando ?n= en la URL');

    soap.createClient(urlWsdl, (err, client) => {
        if (err) return res.status(500).send('Error conectando al servicio SOAP');

        client.NumberToWords({ ubiNum: parseInt(num) }, (err, result) => {
            if (err) return res.status(500).send('Error en la petición SOAP');
            
            const respuestaIngles = result.NumberToWordsResult;
            const respuestaEspanol = writtenNumber(parseInt(num), { lang: 'es' });
            
            res.send(`Servicio respondió en inglés: "${respuestaIngles}". Traducido a Español: ${respuestaEspanol}`);
        });
    });
});

app.listen(3001, () => console.log('Servidor V2 SOAP -> Traducción corriendo en http://localhost:3001'));