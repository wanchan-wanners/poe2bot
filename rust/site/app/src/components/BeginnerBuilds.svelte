<script lang="ts">
  import { useApp } from '../lib/app-state.svelte';
  import { BEGINNER_BUILDS } from '../lib/beginner-builds';
  import { classIcon } from '../lib/classes';
  import Badge from '../ui/Badge.svelte';
  import { classColor } from '../ui/colors';
  import TextLink from '../ui/TextLink.svelte';
  import ClassSigil from './ClassSigil.svelte';

  const app = useApp();
</script>

<p class="about">Picked for a smooth first campaign. Each card links to the full guide on Mobalytics, which has the gems, gear and passive tree for every act.</p>
<ul class="builds" role="list">
  {#each BEGINNER_BUILDS as b (b.url)}
    <li style:--cc={classColor(b.cls)}>
      <div class="head">
        <ClassSigil icon={app.data ? classIcon(app.data, b.cls) : null} letter={b.cls.charAt(0)} />
        <div>
          <h2>{b.name}</h2>
          <span class="cls">{b.cls} &middot; {b.asc}</span>
        </div>
      </div>
      <div class="row">
        {#each b.tags as tag (tag)}<Badge>{tag}</Badge>{/each}
        {#if b.unfinished}<Badge tone="gold">{b.unfinished}</Badge>{/if}
      </div>
      <p>{b.about}</p>
      <ul class="row" role="list" aria-label="Main skills">
        {#each b.skills as skill (skill)}<li class="skill">{skill}</li>{/each}
      </ul>
      <div class="foot">
        <span>Guide by <b>{b.by}</b></span>
        <TextLink href={b.url} kind="external">Open guide<span class="sr">: {b.name}</span></TextLink>
      </div>
    </li>
  {/each}
</ul>

<style>
  .about { margin: 0 0 var(--s-4); color: var(--muted); font-style: italic; }
  ul { list-style: none; margin: 0; padding: 0; }
  .builds { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(360px, 100%), 1fr)); gap: var(--s-3); }
  /* Glass plates like the tips, lit from above in the class colour. */
  .builds > li {
    position: relative; display: flex; flex-direction: column; gap: var(--s-3); min-width: 0; padding: var(--s-4);
    background: radial-gradient(ellipse 70% 60% at 50% 0%, color-mix(in srgb, var(--cc) 14%, transparent), transparent 75%), var(--grain), var(--glass);
    border: 1px solid; border-color: #6e5434 #4e3a24 #3a2a18 #4e3a24; box-shadow: 0 0 0 1px #050403, var(--bevel);
  }
  .builds > li::before { content: ''; position: absolute; left: 0; right: 0; top: 0; height: 2px; background: linear-gradient(90deg, transparent, var(--cc) 30%, var(--cc) 70%, transparent); }
  .head { display: flex; align-items: center; gap: var(--s-3); }
  h2 { margin: 0; color: var(--gold-hi); font: 400 var(--t-lg)/1.3 var(--font-display); letter-spacing: var(--track); text-shadow: 0 1px 0 #000; }
  .cls { color: color-mix(in srgb, var(--cc) 60%, var(--fg)); font-size: var(--t-sm); }
  .row { display: flex; flex-wrap: wrap; gap: var(--s-2); }
  p { margin: 0; }
  .skill { padding: 0 var(--s-2); border: 1px solid color-mix(in srgb, var(--cc) 45%, transparent); background: color-mix(in srgb, var(--cc) 14%, transparent); font-size: var(--t-sm); }
  .foot { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--s-2); margin-top: auto; padding-top: var(--s-3); border-top: 1px solid var(--line); color: var(--muted); font-size: var(--t-sm); }
  .foot b { color: var(--fg); font-weight: 600; }
  @media (max-width: 767px) { .foot :global(a) { min-height: 44px; } }
</style>
