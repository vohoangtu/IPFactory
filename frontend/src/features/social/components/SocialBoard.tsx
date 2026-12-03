'use client';

import { useEffect, useState } from 'react';
import { BarChart, Bar, LineChart, Line, XAxis, YAxis, Tooltip, ResponsiveContainer } from 'recharts';
import type { PublicationContext } from 'centrifuge';
import { getCentrifuge } from '@/shared/lib/centrifugo';
import { parseEnvelope } from '@/shared/realtime/envelope';
import { opinionBuckets } from '../lib/buckets';
import { useCascade, useOpinions, usePosts, useSamples, type PostRow } from '../hooks';

export function SocialBoard({ universeId }: { universeId: number | null }) {
  const [model, setModel] = useState('degroot');
  const [epsilon, setEpsilon] = useState(0.2);
  const [probability, setProbability] = useState(0.5);
  const [maxSteps, setMaxSteps] = useState(1);
  const [convergence, setConvergence] = useState(0);
  const [live, setLive] = useState<PostRow[]>([]);
  const opinions = useOpinions(universeId);
  const samples = useSamples(universeId);
  const posts = usePosts(universeId);
  const cascade = useCascade(universeId ?? 0);

  useEffect(() => {
    if (universeId == null) return;
    const centrifuge = getCentrifuge();
    centrifuge.connect();
    const sub = centrifuge.newSubscription(`universes:${universeId}`);
    const onPublication = (ctx: PublicationContext) => {
      const env = parseEnvelope(ctx.data);
      if (!env || env.type !== 'social.post_written' || env.universe_id !== universeId) return;
      const content = typeof env.payload.content === 'string' ? env.payload.content : '';
      const topic = typeof env.payload.topic === 'string' ? env.payload.topic : '';
      const postId = typeof env.payload.post_id === 'number' ? env.payload.post_id : Date.now();
      setLive((rows) => [{ id: postId, actor_id: 0, topic, brief: null, content, status: 'written' }, ...rows].slice(0, 20));
    };
    sub.on('publication', onPublication);
    sub.subscribe();
    return () => {
      sub.unsubscribe();
      centrifuge.removeSubscription(sub);
    };
  }, [universeId]);

  if (universeId == null) {
    return <p className="text-sm text-[var(--color-text-muted)]">Chọn một universe để xem xã hội.</p>;
  }

  const values = (opinions.data?.data ?? []).map((row) => row.value);
  const feed = [...live, ...(posts.data?.data ?? [])].filter((row, index, all) => all.findIndex((item) => item.id === row.id) === index);

  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <form
        className="flex flex-col gap-3 rounded-xl border border-[var(--border-subtle)] p-4"
        onSubmit={(event) => {
          event.preventDefault();
          cascade.mutate({ model, topic: 'stance', epsilon, probability, max_steps: maxSteps, convergence });
        }}
      >
        <label className="flex flex-col gap-1 text-xs uppercase tracking-wider text-[var(--color-text-muted)]">
          Mô hình
          <select className="rounded border border-[var(--border-subtle)] bg-transparent p-2 text-sm normal-case" value={model} onChange={(event) => setModel(event.target.value)}>
            <option value="degroot">DeGroot</option>
            <option value="hegselmann_krause">Hegselmann–Krause</option>
            <option value="independent_cascade">Independent Cascade</option>
          </select>
        </label>
        <label className="text-xs uppercase tracking-wider text-[var(--color-text-muted)]">
          Epsilon
          <input className="mt-1 w-full rounded border border-[var(--border-subtle)] bg-transparent p-2 text-sm" type="number" step="0.05" value={epsilon} onChange={(event) => setEpsilon(Number(event.target.value))} />
        </label>
        <label className="text-xs uppercase tracking-wider text-[var(--color-text-muted)]">
          Xác suất
          <input className="mt-1 w-full rounded border border-[var(--border-subtle)] bg-transparent p-2 text-sm" type="number" step="0.05" value={probability} onChange={(event) => setProbability(Number(event.target.value))} />
        </label>
        <label className="text-xs uppercase tracking-wider text-[var(--color-text-muted)]">
          Số bước
          <input className="mt-1 w-full rounded border border-[var(--border-subtle)] bg-transparent p-2 text-sm" type="number" min={1} max={64} value={maxSteps} onChange={(event) => setMaxSteps(Number(event.target.value))} />
        </label>
        <label className="text-xs uppercase tracking-wider text-[var(--color-text-muted)]">
          Ngưỡng hội tụ
          <input className="mt-1 w-full rounded border border-[var(--border-subtle)] bg-transparent p-2 text-sm" type="number" step="0.0001" value={convergence} onChange={(event) => setConvergence(Number(event.target.value))} />
        </label>
        <button type="submit" className="rounded bg-[var(--color-primary)] px-3 py-2 text-sm text-black" disabled={cascade.isPending}>
          Chạy cascade
        </button>
      </form>
      <div className="rounded-xl border border-[var(--border-subtle)] p-4">
        <p className="mb-2 font-mono text-xs uppercase tracking-wider text-[var(--color-text-muted)]">
          Phân bố ý kiến · polarization {opinions.data?.polarization?.toFixed(4) ?? '—'}
        </p>
        <div className="h-48">
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={opinionBuckets(values)}>
              <XAxis dataKey="name" />
              <YAxis allowDecimals={false} />
              <Tooltip />
              <Bar dataKey="count" fill="var(--color-primary)" />
            </BarChart>
            </ResponsiveContainer>
          </div>
        </div>
      <div className="rounded-xl border border-[var(--border-subtle)] p-4 lg:col-span-2">
        <p className="mb-2 font-mono text-xs uppercase tracking-wider text-[var(--color-text-muted)]">Polarization theo tick</p>
        <div className="h-48">
          <ResponsiveContainer width="100%" height="100%">
            <LineChart data={samples.data?.data ?? []}>
              <XAxis dataKey="tick" />
              <YAxis />
              <Tooltip />
              <Line dataKey="polarization" stroke="var(--color-primary)" dot={false} />
            </LineChart>
          </ResponsiveContainer>
        </div>
      </div>
      <ul className="flex flex-col gap-2 lg:col-span-2" aria-label="Bài đăng">
        {feed.map((post) => (
          <li key={post.id} className="rounded-xl border border-[var(--border-subtle)] p-3 text-sm">
            <span className="font-mono text-xs text-[var(--color-text-muted)]">{post.status} · {post.topic}</span>
            <p>{post.content || post.brief || 'Đang chờ Loom.'}</p>
          </li>
        ))}
      </ul>
    </div>
  );
}
