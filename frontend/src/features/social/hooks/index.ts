'use client';

import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { apiClient } from '@/shared/lib/apiClient';

export interface OpinionRow {
  actor_id: number;
  topic: string;
  value: number;
}

export interface SampleRow {
  tick: number;
  topic: string;
  polarization: number;
}

export interface PostRow {
  id: number;
  actor_id: number;
  topic: string;
  brief: string | null;
  content: string | null;
  status: string;
}

export function useOpinions(universeId: number | null) {
  return useQuery({
    queryKey: ['social-opinions', universeId],
    enabled: universeId != null,
    queryFn: async () => (await apiClient.get(`/v1/social/universes/${universeId}/opinions`)).data as { data: OpinionRow[]; polarization: number },
  });
}

export function useSamples(universeId: number | null) {
  return useQuery({
    queryKey: ['social-samples', universeId],
    enabled: universeId != null,
    queryFn: async () => (await apiClient.get(`/v1/social/universes/${universeId}/samples`)).data as { data: SampleRow[] },
  });
}

export function usePosts(universeId: number | null) {
  return useQuery({
    queryKey: ['social-posts', universeId],
    enabled: universeId != null,
    queryFn: async () => (await apiClient.get(`/v1/social/universes/${universeId}/posts`)).data as { data: PostRow[] },
  });
}

export function useCascade(universeId: number) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: async (body: { model: string; topic: string; epsilon: number; probability: number; max_steps: number; convergence: number }) =>
      (await apiClient.post('/v1/social/cascade', { universe_id: universeId, ...body })).data,
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ['social-opinions', universeId] });
      void client.invalidateQueries({ queryKey: ['social-samples', universeId] });
    },
  });
}
