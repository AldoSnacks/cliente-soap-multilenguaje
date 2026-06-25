import express from 'express';
import writtenNumber from 'written-number';

const app = express();

app.get('/', (req, res) => {
    const num = req.query.n;
    if (!num) return res.status(400).send('Por favor introduce un numero usando ?n= en la URL');

    const numeroEnLetras = writtenNumber(parseInt(num), { lang: 'es' });
    res.send(`Resultado Nativo (Español): ${numeroEnLetras}`);
});

app.listen(3002, () => console.log('Servidor V3 Nativo (Español) corriendo en http://localhost:3002'));