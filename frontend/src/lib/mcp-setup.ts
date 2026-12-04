// Brancher une IA sur le serveur MCP du musee, au nom du visiteur.

export const MCP_PATH = '/mcp';

/** Commande Claude Code qui branche le musee avec le jeton du visiteur. */
export function claudeMcpCommand(origin: string, token: string): string {
	return `claude mcp add --transport http memorama ${origin}${MCP_PATH} --header "Authorization: Bearer ${token}"`;
}
