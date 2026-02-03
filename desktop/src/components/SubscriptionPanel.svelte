<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from "$lib/components/ui/card";
  import { Badge } from "$lib/components/ui/badge";
  import { Separator } from "$lib/components/ui/separator";
  import { toast } from "svelte-sonner";
  import { Crown, Check, Sparkles, Zap, Users, Shield, Clock } from "lucide-svelte";

  export let subscription: any;

  const plans = [
    {
      id: "free",
      name: "Free",
      price: 0,
      description: "Perfect for trying out",
      features: [
        "Local AI Models (Whisper, NLLB, Piper)",
        "Unlimited local transcription",
        "Basic translation quality",
        "Community support",
      ],
      notIncluded: [
        "Cloud API Integration",
        "Priority support",
        "Advanced settings",
      ],
      recommended: false,
      buttonText: "Current Plan",
    },
    {
      id: "pro",
      name: "Pro",
      price: 9.99,
      period: "month",
      description: "For power users",
      features: [
        "Everything in Free",
        "Cloud API Integration",
        "OpenAI, DeepL, ElevenLabs",
        "Priority support (24h)",
        "Advanced settings",
      ],
      notIncluded: [
        "Custom model hosting",
        "Team collaboration",
      ],
      recommended: true,
      buttonText: "Upgrade to Pro",
      badge: "Popular",
    },
    {
      id: "enterprise",
      name: "Enterprise",
      price: 49.99,
      period: "month",
      description: "For teams and businesses",
      features: [
        "Everything in Pro",
        "Custom Model Hosting",
        "Team Collaboration",
        "SLA Guarantee (99.9%)",
        "Dedicated Support",
        "Custom integrations",
      ],
      notIncluded: [],
      recommended: false,
      buttonText: "Contact Sales",
    },
  ];

  function handlePlanAction(planId: string) {
    if (planId === "free") {
      toast.info("You're already on the Free plan!");
    } else if (planId === "pro") {
      toast.success("Redirecting to checkout...", {
        description: "This would open the Stripe checkout in production.",
      });
    } else {
      toast.success("Opening contact form...", {
        description: "Our sales team will reach out to you shortly.",
      });
    }
  }
</script>

<div class="space-y-6 pb-6">
  <!-- Current Plan Banner -->
  <Card class={subscription.tier === 'pro' || subscription.tier === 'enterprise' ? "border-primary/50" : ""}>
    <CardContent class="pt-6">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-4">
          <div class="h-12 w-12 rounded-xl bg-primary/10 flex items-center justify-center">
            <Crown class="h-6 w-6 text-primary" />
          </div>
          <div>
            <h3 class="text-lg font-semibold">Current Plan</h3>
            <p class="text-muted-foreground">
              {#if subscription.tier === 'free'}
                Free Plan
              {:else if subscription.tier === 'pro'}
                Pro Plan
              {:else}
                Enterprise Plan
              {/if}
            </p>
          </div>
        </div>
        <div class="text-right">
          {#if subscription.tier === 'free'}
            <Badge variant="secondary">Free Forever</Badge>
          {:else if subscription.is_active}
            <Badge variant="default" class="gap-1">
              <Check class="h-3 w-3" />
              Active
            </Badge>
          {:else}
            <Badge variant="destructive">Inactive</Badge>
          {/if}
        </div>
      </div>

      {#if subscription.trial_active}
        <div class="mt-4 p-3 rounded-lg bg-primary/5 border border-primary/20">
          <div class="flex items-center gap-2 text-primary">
            <Sparkles class="h-4 w-4" />
            <span class="font-medium">Pro Trial Active</span>
          </div>
          <p class="text-sm text-muted-foreground mt-1">
            {subscription.trial_days_remaining} days remaining. Enjoy all Pro features!
          </p>
        </div>
      {/if}
    </CardContent>
  </Card>

  <!-- Pricing Plans -->
  <div>
    <h3 class="text-lg font-semibold mb-4">Choose Your Plan</h3>
    <div class="grid gap-4 md:grid-cols-3">
      {#each plans as plan}
        <Card class={plan.recommended ? "border-primary ring-1 ring-primary" : ""}>
          {#if plan.badge}
            <div class="px-4 pt-4">
              <Badge class="w-full justify-center" variant="default">{plan.badge}</Badge>
            </div>
          {/if}
          <CardHeader class={plan.badge ? "pt-2" : ""}>
            <CardTitle>{plan.name}</CardTitle>
            <CardDescription>{plan.description}</CardDescription>
            <div class="pt-2">
              <span class="text-3xl font-bold">${plan.price}</span>
              {#if plan.period}
                <span class="text-muted-foreground">/{plan.period}</span>
              {:else}
                <span class="text-muted-foreground"> forever</span>
              {/if}
            </div>
          </CardHeader>
          <CardContent class="space-y-4">
            <Separator />
            <ul class="space-y-2">
              {#each plan.features as feature}
                <li class="flex items-start gap-2 text-sm">
                  <Check class="h-4 w-4 text-primary mt-0.5 shrink-0" />
                  <span>{feature}</span>
                </li>
              {/each}
              {#each plan.notIncluded as feature}
                <li class="flex items-start gap-2 text-sm text-muted-foreground">
                  <span class="h-4 w-4 flex items-center justify-center shrink-0">—</span>
                  <span>{feature}</span>
                </li>
              {/each}
            </ul>
          </CardContent>
          <CardFooter>
            <Button 
              class="w-full" 
              variant={plan.recommended ? "default" : "outline"}
              disabled={subscription.tier === plan.id}
              on:click={() => handlePlanAction(plan.id)}
            >
              {#if subscription.tier === plan.id}
                Current Plan
              {:else}
                {plan.buttonText}
              {/if}
            </Button>
          </CardFooter>
        </Card>
      {/each}
    </div>
  </div>

  <!-- FAQ -->
  <Card>
    <CardHeader>
      <CardTitle>Frequently Asked Questions</CardTitle>
    </CardHeader>
    <CardContent class="space-y-4">
      <div>
        <h4 class="font-medium mb-1">Can I use my own API keys?</h4>
        <p class="text-sm text-muted-foreground">
          Yes! You can add your own OpenAI, DeepL, and ElevenLabs API keys in settings. 
          This gives you full control and you only pay for what you use.
        </p>
      </div>
      <Separator />
      <div>
        <h4 class="font-medium mb-1">What happens when my trial ends?</h4>
        <p class="text-sm text-muted-foreground">
          You'll be automatically downgraded to the Free plan. Your settings and preferences 
          are saved, so you can upgrade anytime to get your Pro features back.
        </p>
      </div>
      <Separator />
      <div>
        <h4 class="font-medium mb-1">Is my data private?</h4>
        <p class="text-sm text-muted-foreground">
          Absolutely. When using local models, nothing leaves your device. When using cloud APIs, 
          only the necessary audio/text is sent. We never store your data.
        </p>
      </div>
    </CardContent>
  </Card>
</div>
