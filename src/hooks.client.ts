// SvelteKit client hooks
import type { HandleClientError } from "@sveltejs/kit/hooks";

export const handleError: HandleClientError = ({ error, event }) => {
	console.error("Client error:", error, event);

	return {
		message: "An error occurred",
	};
};
