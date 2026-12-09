// The /agent route: one step of the coach's agent loop (route, act or check).
// The app runs the loop and the tools on the phone; this Worker holds the
// prompts and the tool schemas, checks every request, and makes one model
// call per request. The request and response shapes are pinned by the
// fixtures in contract/agent, which the engine's tests read too.

export const AGENT_LIMITS = {
  context: 24_000,
  messages: 32,
  message: 4_000,
  toolResult: 6_000,
  toolCalls: 4,
  arguments: 4_000,
  draft: 4_000,
  evidence: 8_000,
  revise: 5,
  problem: 300,
};

const NOTE_TOOLS = ['add_note', 'update_note', 'forget_note'];
const ALL_TOOLS = ['week_status', 'exercise_history', 'propose_change', ...NOTE_TOOLS];

/** The tools each specialist may call. */
export const TOOLS_BY_INTENT = {
  ask: ['week_status', 'exercise_history', ...NOTE_TOOLS],
  change: ALL_TOOLS,
  review: ['exercise_history', 'week_status', ...NOTE_TOOLS],
  checkin: ALL_TOOLS,
  chat: NOTE_TOOLS,
};

const STEPS = ['route', 'act', 'check'];
const text = (s, max) => typeof s === 'string' && s.length <= max;

/**
 * One message with only the fields the model needs, or what is wrong with it.
 * `tools` lists the tool names allowed, or is null when the step has no tools.
 */
function readMessage(m, tools) {
  const L = AGENT_LIMITS;
  const { role, content } = m ?? {};
  if (tools && role === 'tool') {
    if (typeof m.tool_call_id !== 'string' || !m.tool_call_id) return 'a tool result needs its tool_call_id';
    return text(content, L.toolResult) ? { role, tool_call_id: m.tool_call_id, content } : 'bad message';
  }
  if (tools && role === 'assistant' && m.tool_calls !== undefined) {
    const calls = m.tool_calls;
    if (!Array.isArray(calls) || calls.length === 0) return 'bad tool call';
    if (calls.length > L.toolCalls) return 'too many tool calls';
    if (content !== null && !text(content, L.message)) return 'bad message';
    const clean = [];
    for (const c of calls) {
      const { name, arguments: args } = c?.function ?? {};
      if (typeof c?.id !== 'string' || !c.id || c.type !== 'function' || typeof name !== 'string' || !text(args, L.arguments)) {
        return 'bad tool call';
      }
      if (!tools.includes(name)) return 'tool not allowed for this intent';
      clean.push({ id: c.id, type: 'function', function: { name, arguments: args } });
    }
    return { role, content, tool_calls: clean };
  }
  // Only the athlete and the coach speak; a caller cannot add system messages.
  if (!['user', 'assistant'].includes(role) || !text(content, L.message) || m.tool_calls !== undefined) return 'bad message';
  return { role, content };
}

/** The validated /agent request, or a string saying what is wrong with it. */
export function validateAgentBody(data) {
  const L = AGENT_LIMITS;
  const { step, intent, context, messages, revise } = data ?? {};
  if (!STEPS.includes(step)) return 'unknown step';
  if (step === 'act' && !Object.hasOwn(TOOLS_BY_INTENT, intent)) return 'unknown intent';
  if (!text(context, L.context)) return 'context missing or too long';
  if (!Array.isArray(messages) || messages.length === 0 || messages.length > L.messages) return 'bad message list';
  const tools = step === 'act' ? TOOLS_BY_INTENT[intent] : null;
  const clean = [];
  for (const m of messages) {
    const read = readMessage(m, tools);
    if (typeof read === 'string') return read;
    clean.push(read);
  }
  const last = clean.at(-1);

  if (step !== 'act') {
    if (last.role !== 'user') return 'the last message must come from the athlete';
    if (step === 'route') return { step, context, messages: clean };
    if (!data.draft || !text(data.draft, L.draft)) return 'draft missing or too long';
    if (!text(data.evidence, L.evidence)) return 'evidence missing or too long';
    return { step, context, messages: clean, draft: data.draft, evidence: data.evidence };
  }

  if (revise !== undefined && !(Array.isArray(revise) && revise.length > 0 && revise.length <= L.revise && revise.every((p) => text(p, L.problem)))) {
    return 'bad revise list';
  }
  // A revision sends the draft back with the problems found in it.
  const draft = revise !== undefined && last.role === 'assistant' && !last.tool_calls;
  if (last.role !== 'user' && last.role !== 'tool' && !draft) return 'the last message must come from the athlete or a tool';
  return {
    step,
    intent,
    context,
    messages: clean,
    ...(data.final === true && { final: true }),
    ...(revise !== undefined && { revise }),
  };
}
