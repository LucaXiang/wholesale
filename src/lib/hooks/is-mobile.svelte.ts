
const DEFAULT_MOBILE_BREAKPOINT = 768;

export class IsMobile {
	current = $state(false);

	constructor(breakpoint = DEFAULT_MOBILE_BREAKPOINT) {
		$effect(() => {
			const mql = window.matchMedia(`(max-width: ${breakpoint - 1}px)`);
			
			const onChange = () => {
				this.current = mql.matches;
			};
			
			onChange();
			
			mql.addEventListener("change", onChange);
			
			return () => {
				mql.removeEventListener("change", onChange);
			};
		});
	}
}
