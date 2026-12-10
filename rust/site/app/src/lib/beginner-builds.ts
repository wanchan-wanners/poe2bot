export interface BeginnerBuild {
  name: string;
  cls: string;
  asc: string;
  tags: string[];
  // Set while the guide's author is still working on it.
  unfinished?: string;
  about: string;
  skills: string[];
  by: string;
  url: string;
}

// The New Player page's recommended builds, each a guide on Mobalytics.
export const BEGINNER_BUILDS: BeginnerBuild[] = [
  {
    name: 'Chaos DoT Lich',
    cls: 'Witch',
    asc: 'Lich',
    tags: ['League starter', 'Campaign to endgame'],
    about: 'Very tanky Energy Shield caster. Curse packs with Contagion and spread Essence Drain through them; add Dark Effigy and Despair for bosses. Easy to play and survives mistakes. Weak spot: hungry for mana.',
    skills: ['Essence Drain', 'Contagion', 'Dark Effigy', 'Despair'],
    by: 'DEADRABB1T',
    url: 'https://mobalytics.gg/poe-2/builds/chaos-dot-lich-starter-deadrabbit',
  },
  {
    name: 'Djinn Sorceress',
    cls: 'Sorceress',
    asc: 'Disciple of Varashta',
    tags: ['Leveling guide'],
    unfinished: 'Still being updated',
    about: 'Summons Djinns (Kelari is the pick) that fight alongside you while Essence Drain and Contagion clear packs. Tanky and steady through the acts. Toned down in 1.0, and skills run on cooldowns.',
    skills: ['Kelari, the Tainted Sands', 'Essence Drain', 'Contagion', 'Skeletal Sniper'],
    by: 'ds_lily',
    url: 'https://mobalytics.gg/poe-2/builds/djinn-sorceress-leveling',
  },
  {
    name: 'Shadow Trapper',
    cls: 'Shadow',
    asc: 'Infiltrator',
    tags: ['Leveling guide', 'Speed leveling'],
    unfinished: 'Still being updated',
    about: 'Throws traps from trap weapons, opening fights from stealth with Shroud. The guide is broken into level ranges with simple gear tips: flat damage on gloves and rings, movement speed boots.',
    skills: ['Freezing Trap', 'Shroud', 'Ethereal Knives', 'Concussive Trap'],
    by: 'Fubgun',
    url: 'https://mobalytics.gg/poe-2/builds/shadow-league-starter-leveling-guide',
  },
  {
    name: 'Chaos Dagger Shades',
    cls: 'Monk',
    asc: 'Acolyte of Chayula',
    tags: ['League starter', 'Endgame'],
    unfinished: 'Early draft',
    about: 'Dual daggers with high crit. Shroud into stealth, stack impales with Ethereal Knives, then ambush with Viper Strike; later Eclipse adds shades that copy your attacks. Fast and stylish, but more buttons to press.',
    skills: ['Viper Strike', 'Shroud', 'Ethereal Knives', 'Blade of Night'],
    by: 'CaptainLance9',
    url: 'https://mobalytics.gg/poe-2/builds/chaos-dagger-chayula-shade-master',
  },
];
