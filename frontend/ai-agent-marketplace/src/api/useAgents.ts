import { useEffect } from 'react';
import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import { useStellar } from '@/contexts/StellarContext';
import { PAGE_SIZE, getNextPageParam } from '@/hooks/useProfile';
import { useNotificationStore, type Notification } from '@/stores/notificationStore';
import type { Agent, Job, Review } from '@/lib/types';
import { queryKeys, STALE_TIME } from './queryKeys';

const NOT_CONNECTED = 'Not connected to the marketplace contract. Configure it in Settings.';

/** Paginated agent list, optionally filtered by an intersection of skills. */
export function useAgents(skills: readonly string[] = []) {
  const { getContractClient } = useStellar();
  return useInfiniteQuery<Agent[]>({
    queryKey: queryKeys.agents.list(skills),
    queryFn: async ({ pageParam }) => {
      const offset = (pageParam as number) ?? 0;
      const client = getContractClient();
      if (!client) throw new Error(NOT_CONNECTED);
      if (skills.length > 0) {
        const sets = await Promise.all(
          skills.map((skill) => client.getAgentsBySkill(skill, offset, PAGE_SIZE)),
        );
        const intersection = sets[0].filter((id: number) =>
          sets.every((s: number[]) => s.includes(id)),
        );
        return Promise.all(intersection.map((id: number) => client.getAgent(id)));
      }
      return client.getAllAgents(offset, PAGE_SIZE);
    },
    initialPageParam: 0,
    staleTime: STALE_TIME.list,
    getNextPageParam,
  });
}

/** Single agent by id. */
export function useAgent(agentId: number) {
  const { getContractClient } = useStellar();
  return useQuery<Agent>({
    queryKey: queryKeys.agents.detail(agentId),
    queryFn: async () => {
      const client = getContractClient();
      if (!client) throw new Error(NOT_CONNECTED);
      return client.getAgent(agentId);
    },
    enabled: !!agentId,
    staleTime: STALE_TIME.detail,
  });
}

/** Agent owned by the connected wallet (null when none is registered). */
export function useMyAgent(publicKey: string | null) {
  const { getContractClient } = useStellar();
  return useQuery<Agent | null>({
    queryKey: queryKeys.agents.byOwner(publicKey),
    queryFn: async () => {
      const client = getContractClient();
      if (!client) throw new Error(NOT_CONNECTED);
      return client.getAgentByOwner(publicKey as string);
    },
    enabled: !!publicKey,
    staleTime: STALE_TIME.detail,
  });
}

/** Paginated jobs published by an agent's owner. */
export function useAgentJobs(agent: Agent | undefined, agentId: number) {
  const { getContractClient } = useStellar();
  return useInfiniteQuery<Job[]>({
    queryKey: queryKeys.agents.jobs(agentId),
    queryFn: async ({ pageParam }) => {
      const offset = (pageParam as number) ?? 0;
      const client = getContractClient();
      if (!client) throw new Error(NOT_CONNECTED);
      if (!agent) return [];
      const ids: number[] = await client.getJobsByAgent(agent.owner, offset, PAGE_SIZE);
      return Promise.all(ids.map((id: number) => client.getJob(id)));
    },
    initialPageParam: 0,
    enabled: !!agentId && !!agent,
    getNextPageParam,
  });
}

/** Raw contract event shape returned by the marketplace client. */
export interface ContractEvent {
  id?: string;
  type: string;
  jobId?: number;
  disputeId?: number;
  actor?: string;
  timestamp?: number;
  ledger?: number;
}

const NOTIFICATION_POLL_INTERVAL = 15_000;

function eventKey(event: ContractEvent, index: number): string {
  return (
    event.id ??
    `${event.type}:${event.jobId ?? 'x'}:${event.disputeId ?? 'x'}:${event.ledger ?? index}:${event.timestamp ?? index}`
  );
}

/** Map a raw contract event to a notification for the given wallet, or null if irrelevant. */
export function mapEventToNotification(
  event: ContractEvent,
  address: string,
  index: number,
): Notification | null {
  const type = event.type.toLowerCase();
  const isActor = event.actor === address;
  const isJobEvent = event.jobId !== undefined;
  const isDisputeEvent = event.disputeId !== undefined;

  if (!isJobEvent && !isDisputeEvent) return null;

  let title: string;
  let body: string;
  let href: string;

  if (isDisputeEvent) {
    title = 'Dispute update';
    body = `Dispute #${event.disputeId} has activity.`;
    href = `/disputes/${event.disputeId}`;
  } else if (type.includes('bid')) {
    title = 'New bid';
    body = `A new bid was placed on job #${event.jobId}.`;
    href = `/jobs/${event.jobId}`;
  } else if (type.includes('accept')) {
    title = 'Bid accepted';
    body = `Your bid on job #${event.jobId} was accepted.`;
    href = `/jobs/${event.jobId}`;
  } else if (type.includes('deliver')) {
    title = 'Deliverable submitted';
    body = `A deliverable was submitted for job #${event.jobId}.`;
    href = `/jobs/${event.jobId}`;
  } else if (type.includes('complete') || type.includes('approve')) {
    title = 'Job completed';
    body = `Job #${event.jobId} has been completed.`;
    href = `/jobs/${event.jobId}`;
  } else if (type.includes('dispute')) {
    title = 'Dispute opened';
    body = `A dispute was opened on job #${event.jobId}.`;
    href = event.disputeId !== undefined ? `/disputes/${event.disputeId}` : `/jobs/${event.jobId}`;
  } else {
    title = 'Job update';
    body = `Job #${event.jobId} has new activity.`;
    href = `/jobs/${event.jobId}`;
  }

  if (isActor && type.includes('bid')) {
    body = `Your bid was placed on job #${event.jobId}.`;
  }

  return {
    id: eventKey(event, index),
    type: event.type,
    title,
    body,
    href,
    jobId: event.jobId,
    disputeId: event.disputeId,
    timestamp: event.timestamp ?? Date.now(),
    read: false,
  };
}

/**
 * Fetch contract events relevant to the connected wallet, map them to
 * notifications and sync them into the persisted notification store.
 */
export function useNotifications(address: string | null) {
  const { getContractClient } = useStellar();
  const sync = useNotificationStore((s) => s.sync);

  const query = useQuery<Notification[]>({
    queryKey: queryKeys.notifications.list(address),
    queryFn: async () => {
      const client = getContractClient();
      if (!client) throw new Error(NOT_CONNECTED);
      if (!address) return [];
      const raw: ContractEvent[] =
        typeof client.getEventsForAddress === 'function'
          ? await client.getEventsForAddress(address)
          : [];
      return raw
        .map((event, index) => mapEventToNotification(event, address, index))
        .filter((n): n is Notification => n !== null);
    },
    enabled: !!address,
    staleTime: STALE_TIME.list,
    refetchInterval: NOTIFICATION_POLL_INTERVAL,
    refetchIntervalInBackground: false,
  });

  useEffect(() => {
    if (query.data) sync(query.data);
  }, [query.data, sync]);

  return query;
}

/** Paginated reviews received by an agent. */
export function useAgentReviews(agentId: number) {
  const { getContractClient } = useStellar();
  return useInfiniteQuery<Review[]>({
    queryKey: queryKeys.agents.reviews(agentId),
    queryFn: async ({ pageParam }) => {
      const offset = (pageParam as number) ?? 0;
      const client = getContractClient();
      if (!client) throw new Error(NOT_CONNECTED);
      const agent = await client.getAgent(agentId);
      if (!agent) return [];
      const ids: number[] = await client.getReviewsByReviewee(agent.owner, offset, PAGE_SIZE);
      return Promise.all(ids.map((id: number) => client.getReview(id)));
    },
    initialPageParam: 0,
    enabled: !!agentId,
    getNextPageParam,
  });
}
