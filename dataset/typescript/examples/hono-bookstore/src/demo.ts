import { createApp } from './app.js';

const app = createApp();
const created = await app.request('http://localhost/books', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    title: 'The Local Library', author: 'Alex Example', isbn: '9780306406157', priceCents: 1800, stock: 4,
  }),
});
if (created.status !== 201) throw new Error('The local create request failed.');
console.log('Created book:', await created.json());

const listed = await app.request('http://localhost/books?inStock=true');
if (listed.status !== 200) throw new Error('The local list request failed.');
console.log('Available books:', await listed.json());
