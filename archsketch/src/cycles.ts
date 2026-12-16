import { DependencyEdge } from './types';

/** Iterative Tarjan SCC algorithm; avoids recursion limits on large dependency graphs. */
export function findCycles(edges: DependencyEdge[]): string[][] {
  const next = new Map<string, string[]>();
  for (const { from, to } of edges) {
    if (!next.has(from)) next.set(from, []);
    next.get(from)!.push(to);
    if (!next.has(to)) next.set(to, []);
  }

  const index = new Map<string, number>();
  const low = new Map<string, number>();
  const componentStack: string[] = [];
  const onStack = new Set<string>();
  const cycles: string[][] = [];
  let nextIndex = 0;

  type Frame = { node: string; parent?: string; cursor: number };
  for (const start of next.keys()) {
    if (index.has(start)) continue;
    const frames: Frame[] = [];
    const enter = (node: string, parent?: string) => {
      index.set(node, nextIndex);
      low.set(node, nextIndex++);
      componentStack.push(node);
      onStack.add(node);
      frames.push({ node, parent, cursor: 0 });
    };
    enter(start);

    while (frames.length) {
      const frame = frames[frames.length - 1];
      const neighbors = next.get(frame.node) ?? [];
      if (frame.cursor < neighbors.length) {
        const child = neighbors[frame.cursor++];
        if (!index.has(child)) enter(child, frame.node);
        else if (onStack.has(child)) low.set(frame.node, Math.min(low.get(frame.node)!, index.get(child)!));
        continue;
      }

      frames.pop();
      if (frame.parent !== undefined) {
        low.set(frame.parent, Math.min(low.get(frame.parent)!, low.get(frame.node)!));
      }
      if (low.get(frame.node) === index.get(frame.node)) {
        const group: string[] = [];
        let member: string;
        do {
          member = componentStack.pop()!;
          onStack.delete(member);
          group.push(member);
        } while (member !== frame.node);
        if (group.length > 1) cycles.push(group.sort());
      }
    }
  }
  return cycles;
}
