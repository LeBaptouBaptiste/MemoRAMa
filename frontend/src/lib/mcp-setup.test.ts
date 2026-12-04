import { describe, expect, it } from 'vitest';
import { claudeMcpCommand } from './mcp-setup';

describe('claudeMcpCommand', () => {
	it('points Claude Code at the museum with the visitor token', () => {
		expect(claudeMcpCommand('https://musee.test', 'abc123')).toBe(
			'claude mcp add --transport http memorama https://musee.test/mcp --header "Authorization: Bearer abc123"'
		);
	});
});
