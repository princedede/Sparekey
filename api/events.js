import { neon } from '@neondatabase/serverless';
export default async function handler(req, res) {
  const sql = neon(process.env.DATABASE_URL);
  if (req.method === 'POST') {
    const { vault, action, tx } = req.body ?? {};
    if (!/^C[A-Z2-7]{55}$/.test(vault) || !/^[a-z]{1,12}$/.test(action) || !/^[0-9a-f]{64}$/.test(tx))
      return res.status(400).json({ error: 'Invalid event' });
    await sql`insert into events (vault, action, tx) values (${vault}, ${action}, ${tx}) on conflict (tx) do nothing`;
    return res.status(201).json({ ok: true });
  }
  res.json(await sql`select action, tx, at from events where vault = ${String(req.query.vault ?? '')} order by at desc limit 20`);
}
