//! The Journal: the current story goal and side quests, derived entirely from story flags
//! (so it works with any save, old or new).
use crate::game::party::Party;

pub struct Quest {
    pub title: &'static str,
    pub text: String,
    pub done: bool,
}

/// (chapter title, what to do next)
pub fn main_goal(p: &Party) -> (&'static str, &'static str) {
    let f = |s: &str| p.flag(s);
    if !f("chapter1_clear") {
        let goal = if !f("intro_done") {
            "Talk to Gran Odile in the lighthouse."
        } else if !f("talked_izzy") {
            "Take the Cliff Road down to Saltmere and find Izzy at the festival."
        } else if !f("met_sela") {
            "Tell Mayor Pell that Izzy is ready to raise the Bell."
        } else if !f("heard_of_caves") {
            "Follow Sela to the fishing village of Old Mere."
        } else if !f("elder_talked") {
            "Visit Elder Thessaly in the large house on the west side of Old Mere."
        } else if !f("found_wrench") {
            "Search Kelpwood, east of Old Mere, for any sign of Izzy."
        } else if !f("hask_defeated") {
            "Follow the trampled trail east into the Reef Caves and rescue Izzy."
        } else if !f("orin_talked") {
            "Press on through the Reef Caves to the Bell Sanctum."
        } else if !f("gorrak_defeated") {
            "Stop the Drowned in the Sanctum's great hall, before they use the Bell."
        } else {
            "Follow the Bell's voice."
        };
        return ("Chapter 1: The Drowned Bell", goal);
    }
    if !f("ch2_done") {
        let goal = if !f("cinderfall_seen") {
            "Find the village to the east, where the smoke rises."
        } else if !f("kael_quest") {
            "Speak with Forgemother Kael in Cinderfall's forge hall."
        } else if !f("cinderjaw_defeated") {
            "Take the north road out of Cinderfall into the Ashen Wastes."
        } else if !f("pyraxis_defeated") {
            "Descend through the Forge Depths, east of the Wastes, to the Crucible and claim the Heartfire."
        } else {
            "Speak with Kael in the Crucible."
        };
        return ("Chapter 2: The Ember Bell", goal);
    }
    if !f("ch3_done") {
        let goal = if !f("rimehaven_seen") {
            "Follow the smoke east across the frozen bay."
        } else if !f("ilse_quest") {
            "Find whoever keeps Rimehaven's boilers running. Try the laboratory."
        } else if !f("frostwarden_defeated") {
            "Cross the Glacier Pass, east along the Frozen Coast."
        } else if !f("bellheart_found") {
            "Search the Clockwork Vault beyond the Glacier Pass for the Bellheart."
        } else if !f("colossus_defeated") {
            "Climb the Belfry in Rimehaven and keep the Rime Colossus off the Bell."
        } else {
            "Watch the frozen bay."
        };
        return ("Chapter 3: The Frost Bell", goal);
    }
    let goal = if !f("halls_seen") {
        "Cross the Hollow Sea and find a way onward."
    } else if !f("triple_tech") {
        "Answer the call from the great hall at the heart of the Echo Halls."
    } else if !f("hollow_defeated") {
        "Climb the Hollow Spire, north of the Echo Halls, to the Dawn Bell. Find Vesper."
    } else {
        "The tide is calm. Your story is complete."
    };
    ("Chapter 4: The Hollow Tide", goal)
}

pub fn side_quests(p: &Party) -> Vec<Quest> {
    let f = |s: &str| p.flag(s);
    let mut v = vec![];
    if f("grotto_quest") {
        let (text, done) = if !f("sigrun_saved") {
            ("Hilde's daughter Sigrun went into the Glass Grotto, south-east of Cinderfall. Find her.", false)
        } else if !f("sigrun_thanked") {
            ("Sigrun is safe. Tell Hilde in Cinderfall.", false)
        } else {
            ("Sigrun is home with her mother.", true)
        };
        v.push(Quest { title: "The Forger's Daughter", text: text.into(), done });
    }
    if f("lamp_quest") {
        let (text, done) = if !f("specter_defeated") {
            ("Take Old Gerta's iron key to the lighthouse out on the frozen bay and see what keeps the lamp.", false)
        } else {
            ("The old lamp burns again over the frozen bay.", true)
        };
        v.push(Quest { title: "The Keeper's Lamp", text: text.into(), done });
    }
    if f("ch4_started") {
        let n = ["echo_a_home", "echo_b_home", "echo_c_home"].iter().filter(|s| f(s)).count();
        let text = if n == 3 {
            "Every echo on Hollow Shore has gone home.".to_string()
        } else if f("garden_seen") {
            crate::i18n::trf("Echoes on Hollow Shore have lost pieces of themselves. The Memory Garden holds lost moments. ({}/3 returned)", &[&(n).to_string()])
        } else {
            crate::i18n::trf("Echoes on Hollow Shore have lost pieces of themselves. Maybe the moments drifted somewhere nearby. ({}/3 returned)", &[&(n).to_string()])
        };
        v.push(Quest { title: "Lost Moments", text, done: n == 3 });
    }
    if f("garden_seen") {
        let (text, done) = if !f("echo_gorrak_defeated") {
            ("Something old and hungry stirs at the far end of the Memory Garden.", false)
        } else {
            ("The Hollow's memory of the Maw is gone.", true)
        };
        v.push(Quest { title: "Echo of the Maw", text: text.into(), done });
    }
    v
}
