<script lang="ts">
	import { cn } from "$lib/utils";
	import { badgeVariants, type Variant } from ".";

	let className: string | undefined | null = undefined;
	export let variant: Variant = "default";
	export { className as class };
	export let href: string | undefined = undefined;
</script>

<svelte:element
	this={href ? "a" : "span"}
	{href}
	class={cn(badgeVariants({ variant }), className)}
	{...$$restProps}
>
	<slot />
</svelte:element>
