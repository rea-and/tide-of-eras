//! Optional content for chapters 2-4: world maps, side quests (Glass Grotto, the frozen lighthouse,
//! the Memory Garden) and extra townsfolk whose lines change as the story moves on.
//! Checked before the chapter modules, so it can extend a few chapter NPCs.
use crate::engine::script::Cmd::*;
use crate::engine::script::*;

pub fn script(id: &str) -> Vec<Cmd> {
    match id {
        // ------------------------------------------------------------ world maps
        "isle_enter" => vec![if_flag("isle_seen", vec![], vec![Banner("Emberhold", "Isle of the Forge-folk"), Flag("isle_seen")])],
        "coast_enter" => vec![if_flag(
            "coast_seen",
            vec![],
            vec![Banner("The Frozen Coast", "Year 1650"), say("Sela", "Everything we walked across in Saltmere... buried under snow."), Flag("coast_seen")],
        )],
        "sea_enter" => vec![if_flag("sea_seen", vec![], vec![Banner("The Hollow Sea", "Outside time"), Flag("sea_seen")])],

        // ------------------------------------------------------------ chapter 1 extras
        "shop_kelp_trader" => vec![
            say("Wandering Trader", "Lost in Kelpwood? Me too! For eleven years. Business is excellent. Nobody else sells out here."),
            Shop("kelp_trader"),
        ],

        // ============================================================ CHAPTER 2: the Glass Grotto
        "grotto_deny" => vec![
            say("", "A cave mouth glittering with black glass. Something inside clicks, like a thousand tiny hammers."),
            say("Wren", "No reason to go poking in there. ...Yet."),
        ],
        "hilde" => vec![if_flag(
            "sigrun_saved",
            vec![if_flag(
                "sigrun_thanked",
                vec![say("Hilde", "She's already talking about going back for more glass. I'm going to tie her to the anvil.")],
                vec![
                    Emote("hilde", '!'),
                    say("Hilde", "You brought her home. You actually brought my girl home."),
                    say("Hilde", "I'm a forger, not a poet. So here: the best I have, and every mark in my purse."),
                    Give("lifeember", 2),
                    Gold(1200),
                    say("", "Received 2 Life Embers and 1200 marks."),
                    Flag("sigrun_thanked"),
                ],
            )],
            vec![if_flag(
                "grotto_quest",
                vec![say("Hilde", "The Glass Grotto is south-east, on the coast past the lava river. Please hurry.")],
                vec![
                    say("Hilde", "You're the strangers who talked to the Forgemother. Please, I need help, and no one here will go."),
                    say("Hilde", "My daughter Sigrun went to the Glass Grotto two days ago to gather obsidian for her first blade."),
                    say("Hilde", "She didn't come back. The forgers say the Grotto has a Matriarch. Something big. Something that keeps what it catches."),
                    ask(
                        "Hilde",
                        "Will you look for her?",
                        vec![
                            say("Wren", "We'll find her."),
                            say("Hilde", "The Grotto is south-east of the village, on the coast. The fire keep you."),
                            Flag("grotto_quest"),
                        ],
                        vec![say("Hilde", "...I understand. Everyone has their own fires to tend.")],
                    ),
                ],
            )],
        )],
        "sigrun" => vec![
            say("Sigrun", "The Matriarch spun me up in threads of glass. Pretty, actually. If you ignore the screaming. Mine."),
            say("Sigrun", "I kept a shard from her back. When I'm a real smith I'll make something worthy of it."),
        ],
        "grotto_enter" => vec![if_flag(
            "grotto_seen",
            vec![],
            vec![Banner("Glass Grotto", ""), say("Izzy", "Every wall is a mirror. Every mirror has me in it. Too many Izzys."), Flag("grotto_seen")],
        )],
        "matriarch_scene" => vec![if_flag(
            "matriarch_defeated",
            vec![],
            vec![
                Cam(36, 13),
                say("Sigrun", "Hello?! Is somebody there? Don't touch the threads, they ring when you touch them, and then SHE comes..."),
                Sfx("rumble"),
                Shake(0.8),
                say("Sela", "Too late. Behind her!"),
                say("", "Glass legs unfold from the dark, one after another after another."),
                CamReset,
                Battle("matriarch", true),
                Flag("matriarch_defeated"),
                Hide("matriarch"),
                Cam(36, 13),
                say("Sigrun", "You... you broke her. She's all just glass now."),
                say("Wren", "Your mother sent us. Let's get you home."),
                say("Sigrun", "Mum sent you? Oh, I'm in so much trouble."),
                say("Izzy", "Yeah. But it's the good kind of trouble. The kind where people were worried about you."),
                Flag("sigrun_saved"),
                Hide("sigrun_cave"),
                CamReset,
                say("", "Sigrun ran ahead to Cinderfall."),
            ],
        )],

        // extra Cinderfall townsfolk
        "bellows" => vec![if_flag(
            "cinderjaw_defeated",
            vec![say("Bellows-man Arne", "You killed the ash hound? Then the road's open! I can finally get coal from the Wastes again.")],
            vec![say("Bellows-man Arne", "Twelve days pumping these bellows. I dream in hisses. Whoosh. Whoosh.")],
        )],
        "ash_poet" => vec![
            say("Ash Poet Edda", "'The mountain dreams in fire, the sea dreams in salt, and we dream in bells.' ...Too much? I'm workshopping it."),
        ],
        "ember_kid2" => vec![if_flag(
            "sigrun_saved",
            vec![say("Little Tova", "Sigrun's back! She says you fought a GLASS SPIDER. I want to fight a glass spider.")],
            vec![say("Little Tova", "Sigrun promised to bring me a shiny rock from the Grotto. She's been gone for ages.")],
        )],
        "lookout" => vec![
            say("Lookout Ragna", "From here you can see the whole river of fire. My grandfather said the lava used to run blue. I think he was drunk."),
            say("Lookout Ragna", "There's a chest down by the old lookout post. Nobody's opened it in years. Nobody's brave enough to step that close to the lava."),
        ],

        // ============================================================ CHAPTER 3: the frozen lighthouse
        "lighthouse_deny" => vec![
            say("", "The lighthouse door is sealed by ice a foot thick. From somewhere high above comes a faint, slow tapping."),
            say("Wren", "Gran's door. I've opened it a thousand times. I can't open it now."),
            say("Sela", "Perhaps someone in Rimehaven knows a way in."),
        ],
        "rime_c" => vec![if_flag(
            "specter_defeated",
            vec![
                say("Old Gerta", "I saw it last night. The old lamp on the bay, burning! For the first time in my life."),
                say("Old Gerta", "My great-great-grandmother would have cried. So did I, a little."),
            ],
            vec![if_flag(
                "lamp_quest",
                vec![say("Old Gerta", "The key fits the lighthouse door, if you can find it under the ice. It's on the bay, west of the city.")],
                vec![
                    say("Old Gerta", "My grandmother used to tell of a woman who could make the Bell sing like summer. A Bellwright. Vesper, her name was."),
                    say("Old Gerta", "And her grandmother before her was a lighthouse keeper's girl. From old Saltmere, before the sea came in."),
                    say("Old Gerta", "She said the lamp was a Bell, of a kind. A Bell made of light. And that the keeper never left it, even when the ice came."),
                    say("Wren", "...The keeper's family. Do you remember the name?"),
                    say("Old Gerta", "Halloway. Like the old song. Why do you look like that, boy?"),
                    say("Wren", "That's my name."),
                    Wait(0.8),
                    say("Old Gerta", "...Then this is yours. It's been passed down for four hundred years, waiting for a Halloway."),
                    Sfx("item"),
                    say("", "Old Gerta gave Wren an iron key, cold enough to burn."),
                    say("Old Gerta", "The lighthouse is out on the frozen bay. Go and see what's still keeping the lamp."),
                    Flag("lamp_quest"),
                ],
            )],
        )],
        "lighthouse_enter" => vec![if_flag(
            "lhouse_seen",
            vec![],
            vec![
                Banner("Saltmere Light", "Year 1650"),
                say("Wren", "The stairs Gran climbed every night. Frozen solid. Tap... tap... Something's still up there."),
                Flag("lhouse_seen"),
            ],
        )],
        "specter_scene" => vec![if_flag(
            "specter_defeated",
            vec![],
            vec![
                StopMusic,
                Cam(10, 6),
                Wait(0.8),
                say("???", "...Is it you? Is the tide coming home? I kept the lamp... I kept it as long as I could..."),
                say("Izzy", "Wren. Wren, it's a ghost. It's a ghost holding a lantern. I'm going to scream, politely."),
                say("Wren", "It's a keeper. Look at the coat. It's the same oilskin Gran wears."),
                say("???", "No. No... you're not the tide. You're more thieves of the dark. You want to put my lamp out too."),
                say("Sela", "Wait! We don't want to hurt you!"),
                say("The Last Keeper", "NO ONE TOUCHES THE LAMP!"),
                Music("boss"),
                CamReset,
                Battle("specter", true),
                Cam(10, 6),
                Music("lighthouse"),
                say("The Last Keeper", "...Ah. You fight like a Halloway. Stubborn. All elbows."),
                say("Wren", "I'm Wren Halloway. Odile's grandson."),
                say("The Last Keeper", "Odile's... Then she had a grandson after all. Good. Good."),
                say("The Last Keeper", "I'm so tired, boy. Four hundred years of trimming a wick that wouldn't take. Will you light it? Just once?"),
                Sfx("fire"),
                Flash(0.6),
                Wait(0.6),
                say("", "Wren strikes a light. The great lamp catches, sputters... and blazes."),
                Sfx("bell"),
                Flash(0.4),
                say("The Last Keeper", "There. Like it used to be. A bell made of light."),
                say("The Last Keeper", "Take my lantern. Keep the lamp, keeper. In every age."),
                Flag("specter_defeated"),
                Flag("lamp_lit"),
                Hide("specter"),
                say("", "The Last Keeper fades into the light. Only a lantern remains on the frosted stones."),
                say("Sela", "...Wren."),
                say("Wren", "I'm all right. He's not alone anymore. That's all a keeper ever wants."),
                CamReset,
            ],
        )],

        // extra Rimehaven townsfolk
        "boiler_tender" => vec![if_flag(
            "bellheart_found",
            vec![say("Boiler-tender Mak", "The pipes are singing! Hear that? The Bell's back, and the whole city's warm enough to complain about being too warm.")],
            vec![say("Boiler-tender Mak", "Every pipe in the city runs to the Belfry. When the Bell weakens, the pipes go cold. Feel that? Cold.")],
        )],
        "watchman" => vec![if_flag(
            "lamp_lit",
            vec![say("Watchman Oda", "Did you see the bay last night? The old lighthouse, burning! Folk are calling it a sign.")],
            vec![say("Watchman Oda", "Forty years I've watched the frozen bay. Nothing moves out there but the Choir. And the snow. And me, eventually.")],
        )],
        "teacher" => vec![
            say("Teacher Lin", "I teach the children about the old world. The sea that moved. Gulls. Summer."),
            say("Teacher Lin", "They think I'm making it up. Some days I think so too."),
        ],
        "rime_kid2" => vec![if_flag(
            "specter_defeated",
            vec![say("Nilo", "The lighthouse ghost is gone! My big brother says you EXORCISED it. I don't know what that means but it sounds cool.")],
            vec![say("Nilo", "There's a ghost in the old lighthouse. It taps on the glass at night. Tap. Tap. My brother says it's waiting for someone.")],
        )],
        "ice_fisher" => vec![
            say("Ice-fisher Bram", "We cut holes in the ice and fish for whatever's still swimming under old Saltmere. Mostly boots."),
            say("Ice-fisher Bram", "Pulled up a weathervane once. A gull. I keep it over my door for luck."),
        ],

        // ============================================================ CHAPTER 4: lost moments & the Memory Garden
        "garden_enter" => vec![if_flag(
            "garden_seen",
            vec![],
            vec![
                Banner("Memory Garden", ""),
                say("Sela", "Flowers. In the Hollow. ...These are moments. Small, happy ones that the Hollow hasn't finished eating."),
                say("Izzy", "The echoes on the shore were missing pieces of themselves. Maybe they're here."),
                Flag("garden_seen"),
            ],
        )],
        "echo_a" => lost_moment(
            "moment_name",
            "echo_a",
            "Echo",
            "...was it Tuesday? I was going to say something. Something important. A name. It's on the tip of my...",
            "Tuesday. TUESDAY. That was my daughter's name! Tuesday Marsh. How could I forget... thank you. Thank you.",
            ("megatonic", 3),
        ),
        "echo_b" => lost_moment(
            "moment_boat",
            "echo_b",
            "Echo",
            "I had a boat. Blue. Or green. I'd know it if I saw it. Have you seen a boat?",
            "Blue! It was blue, with a white stripe, and I called her the Gull's Folly. I remember now. I remember the sea.",
            ("lifeember", 2),
        ),
        "echo_c" => lost_moment(
            "moment_song",
            "echo_c",
            "Echo",
            "There was a song my mother sang. Three notes. I can hear the space where it was.",
            "...La, la, laa. That's it. That's her. Oh, I can go now. I can finally go home.",
            ("dawndew", 1),
        ),
        "echo_gorrak_scene" => vec![if_flag(
            "echo_gorrak_defeated",
            vec![],
            vec![
                Cam(30, 15),
                Sfx("roar"),
                Shake(1.5),
                say("Izzy", "No. No no no. We killed you. Six hundred years ago. Last month. Whenever!"),
                say("Sela", "An echo. The Hollow remembers its hunger better than anything."),
                say("Wren", "Then let's make it forget."),
                CamReset,
                Battle("echo_gorrak", true),
                Flag("echo_gorrak_defeated"),
                Hide("echo_gorrak"),
                say("", "The Echo of Gorrak unravels into drifting light. Something heavy and old is left behind in it."),
                say("Sela", "A Tidewright crest. The first Bell-makers wore these. It's warm."),
            ],
        )],
        _ => vec![],
    }
}

/// An echo on the Hollow Shore who lost a moment; return it (found in the Memory Garden) and they fade in peace.
fn lost_moment(item: &'static str, npc: &'static str, who: &'static str, ask_line: &'static str, thanks: &'static str, reward: (&'static str, i32)) -> Vec<Cmd> {
    vec![Cmd::IfItem(
        item,
        b(vec![
            say(who, ask_line),
            Sfx("item"),
            say("", "Wren holds out the lost moment. It drifts from his hands like a warm breath."),
            Take(item, 1),
            say(who, thanks),
            Give(reward.0, reward.1),
            Flash(0.3),
            Hide(npc),
            Flag(match npc {
                "echo_a" => "echo_a_home",
                "echo_b" => "echo_b_home",
                _ => "echo_c_home",
            }),
            say("", "The echo smiles, and is gone. Somewhere, a moment closes gently, like a door."),
        ]),
        b(vec![say(who, ask_line)]),
    )]
}
