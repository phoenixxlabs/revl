//! Short phrases for Claude's spinner, and single words for completed turns.
//! Resolve by design so a custom greeting doesn't change the illustration's story.

use super::{Holiday, Motif};

type Phrases = &'static [&'static str];

impl Holiday {
    pub fn flyby_tip(&self) -> &'static str {
        match self.design {
            "new-years-eve" => "bring out the midnight clock",
            "christmas-eve" => "listen for the sleigh",
            "boxing-day" => "send a wrapped present",
            "holi" => "bring out the bright powders",
            "st-patricks" => "send a shamrock your way",
            "easter" => "call the Easter bunny",
            "earth-day" => "see Earth from space",
            "ramadan" => "look for the crescent and star",
            "eid" => "see the crescent lantern",
            "eid-al-adha" => "welcome a little ram",
            "pride" => "bring out the rainbow",
            "mid-autumn" => "spot the rabbit in the moon",
            "diwali" => "light a diya",
            "thanksgiving" => "roll out a pumpkin",
            "hanukkah" => "see the menorah glow",
            "good-friday" => "watch a dove glide by",
            "easter-monday" => "spot a painted egg",
            "early-may" => "bring out the maypole",
            "summer-bank" => "let the sun in",
            "bonfire-night" => "watch the bonfire glow",
            "canada-day" => "watch a maple leaf drift by",
            "thanksgiving-ca" => "spot an autumn maple leaf",
            "independence-day" => "raise the flag",
            "kwanzaa" => "see the kinara glow",
            "birthday" => "bring out the birthday cake",
            "anniversary" => "send a pair of hearts",
            _ => match self.motif {
                Motif::Christmas => "call the sleigh",
                Motif::Fireworks => "launch a firework",
                Motif::Hearts => "send a winged letter",
                Motif::Blossom => "watch a butterfly flutter by",
                Motif::Harvest => "watch a leaf drift by",
                Motif::Spooky => "let a bat loose",
                Motif::Lanterns => "watch the lanterns float by",
                Motif::Stars => "catch a shooting star",
            },
        }
    }

    pub fn spinners(&self) -> Phrases {
        match self.design {
            "new-year" => &["Turning the calendar", "Watching the first sunrise", "Sweeping up confetti", "Opening a fresh notebook"],
            "new-years-eve" => &["Watching the clock", "Counting down to midnight", "Tossing confetti", "Ringing in the new year"],
            "christmas-eve" => &["Filling stockings", "Wrapping the last gift", "Listening for sleigh bells", "Leaving out a mince pie"],
            "boxing-day" => &["Folding the wrapping paper", "Saving the ribbons", "Packing up leftovers", "Taking a winter walk"],
            "lunar-new-year" => &["Folding red envelopes", "Hanging lanterns", "Setting the reunion table", "Sharing good wishes"],
            "valentines" => &["Folding paper hearts", "Choosing a rose", "Writing a love note", "Sealing the envelope"],
            "holi" => &["Mixing bright colours", "Tossing gulal", "Filling water balloons", "Sharing gujiya"],
            "st-patricks" => &["Picking shamrocks", "Tuning a fiddle", "Learning a reel", "Following the parade"],
            "easter" => &["Painting eggs", "Weaving a basket", "Hiding chocolate eggs", "Following bunny tracks"],
            "earth-day" => &["Planting a sapling", "Saving seeds", "Tending seedlings", "Watching new leaves unfurl"],
            "ramadan" => &["Looking for the crescent", "Sharing the first dates", "Watching the sunset", "Setting the iftar table"],
            "eid" => &["Sharing Eid greetings", "Packing sweets", "Visiting family", "Passing round the dates"],
            "eid-al-adha" => &["Welcoming guests", "Sharing a meal", "Making room at the table", "Delivering gifts"],
            "pride" => &["Unfurling the rainbow flag", "Painting a banner", "Joining the march", "Cheering on the parade"],
            "mid-autumn" => &["Slicing mooncakes", "Pouring tea", "Lighting paper lanterns", "Watching the full moon"],
            "halloween" => &["Carving pumpkins", "Spinning cobwebs", "Stirring the cauldron", "Hanging upside down"],
            "diwali" => &["Lighting diyas", "Drawing a rangoli", "Stringing marigolds", "Sharing mithai"],
            "thanksgiving" => &["Setting the table", "Passing the stuffing", "Cooling a pumpkin pie", "Giving thanks"],
            "hanukkah" => &["Lighting the shamash", "Spinning a dreidel", "Frying latkes", "Filling doughnuts"],
            "good-friday" => &["Taking a quiet moment", "Watching candlelight", "Pausing to reflect", "Listening to the stillness"],
            "easter-monday" => &["Rolling painted eggs", "Finding the last egg", "Packing a picnic", "Walking among daffodils"],
            "early-may" => &["Weaving May crowns", "Winding ribbons", "Dancing round the maypole", "Gathering wildflowers"],
            "spring-bank" => &["Strolling through bluebells", "Making daisy chains", "Following butterflies", "Picking a picnic spot"],
            "summer-bank" => &["Building sandcastles", "Flying a kite", "Collecting shells", "Watching the tide"],
            "bonfire-night" => &["Gathering kindling", "Watching the bonfire", "Drawing with sparklers", "Toasting marshmallows"],
            "thanksgiving-ca" => &["Gathering apples", "Baking butter tarts", "Walking through maple leaves", "Counting geese"],
            "canada-day" => &["Raising the maple leaf", "Hanging red and white flags", "Joining the parade", "Paddling across the lake"],
            "independence-day" => &["Hanging stars and stripes", "Firing up the grill", "Waving sparklers", "Watching fireworks"],
            "kwanzaa" => &["Laying out the mkeka", "Lighting the kinara", "Sharing stories", "Celebrating community"],
            "birthday" => &["Icing the cake", "Blowing up balloons", "Lighting the candles", "Making a wish"],
            "anniversary" => &["Turning album pages", "Revisiting old photos", "Writing a card", "Marking a milestone"],
            _ => self.motif.spinners(),
        }
    }

    /// Tips that only appear on this holiday. Christmas keeps its own in christmas.json.
    pub fn quips(&self) -> Phrases {
        match self.design {
            "celebrate" => &["Small wins count. Commit this one.", "Any day with passing tests is worth celebrating."],
            "new-year" => &["New year, clean branch.", "Resolution: write the test first."],
            "new-years-eve" => &["Ten, nine, eight... is that branch merged yet?", "Leave the old year with a clean working tree."],
            "christmas-eve" => &["Nothing stirring, not even a flaky test.", "Leave cookies for Santa and notes for your reviewer."],
            "boxing-day" => &["Unbox one change at a time.", "Leftovers are great. Leftover TODOs, less so."],
            "lunar-new-year" => {
                &["Sweep out the dead code before the new year arrives.", "May your builds be swift and your logs be quiet."]
            }
            "valentines" => &["Write code your future self will love.", "Roses are red, and so are failing tests."],
            "holi" => &["Add some colour, but keep the diff readable.", "Bright powders everywhere, except in the config."],
            "st-patricks" => &["Luck is good. Tests are better.", "Follow the rainbow to a green build."],
            "easter" => &["Hunt the bugs before someone else finds them.", "Don't put all your eggs in one commit."],
            "easter-monday" => &["There is always one egg left. Check the edge cases.", "Roll forward gently."],
            "earth-day" => &["Reduce, reuse, refactor.", "The greenest code is the code you delete."],
            "ramadan" => &["A calm evening and a clear plan.", "Patience makes for careful work."],
            "eid" => &["Share something good with your team today.", "Good work is sweeter when it's shared."],
            "eid-al-adha" => &["Make room at the table, and in the README.", "Generous comments help the next person."],
            "pride" => &["Every branch belongs here.", "Ship it with pride."],
            "mid-autumn" => &["Share a mooncake, then share the context.", "Step back and see the whole moon."],
            "halloween" => &["Beware of code that only works after midnight.", "Some bugs come back. Write a regression test."],
            "diwali" => &["Shine a light on that dark corner of the code.", "One small lamp is enough to start debugging."],
            "thanksgiving" => &["Thank a maintainer today.", "Don't stuff everything into one pull request."],
            "thanksgiving-ca" => &["A good harvest starts with small commits.", "Rake up the loose ends."],
            "hanukkah" => &["One step at a time. It worked for the candles.", "A little oil goes a long way. So does a little caching."],
            "good-friday" => &["A quiet moment before the next change.", "Slow down and read it once more."],
            "early-may" => &["Keep the ribbons, and the branches, untangled.", "Spring is here. Let that stale branch go."],
            "spring-bank" => &["Take a walk. The answer may be waiting outside.", "Fresh air is an underrated debugger."],
            "summer-bank" => &["Sandcastles and prototypes are both meant to be rebuilt.", "Save your work before the tide comes in."],
            "bonfire-night" => &["Remember, remember to run the tests.", "Stand well back before lighting a big refactor."],
            "canada-day" => &["Sorry, that variable was already taken.", "Paddle together and keep the diff steady."],
            "independence-day" => &["Declare your dependencies.", "Fireworks belong in the sky, not in production."],
            "kwanzaa" => &["Build together and solve it together.", "Purpose first, then the plan."],
            "birthday" => &["Make a wish, then make a commit.", "Another year wiser, another version released."],
            "anniversary" => &["Look back at the first commit. You've come a long way.", "Good projects, like good company, last."],
            _ => &[],
        }
    }

    // The compositor shifts the time suffix by byte length. Each replacement
    // must occupy exactly one terminal column per byte and read as “___ for 5s”.
    pub fn verbs(&self) -> Phrases {
        match self.design {
            "celebrate" => &["Beamed", "Twinkled", "Shimmered"],
            "new-year" => &["Resolved", "Renewed", "Popped", "Dazzled"],
            "new-years-eve" => &["Counted", "Clinked", "Cheered"],
            "christmas-eve" => &["Tiptoed", "Jingled", "Nestled", "Baked"],
            "boxing-day" => &["Unwrapped", "Lounged", "Snoozed"],
            "lunar-new-year" => &["Prospered", "Drummed", "Paraded"],
            "valentines" => &["Swooned", "Charmed", "Adored"],
            "holi" => &["Splashed", "Swirled", "Drenched"],
            "st-patricks" => &["Fiddled", "Jigged", "Shamrocked"],
            "easter" => &["Hopped", "Hunted", "Hatched"],
            "easter-monday" => &["Rolled", "Picnicked", "Nibbled"],
            "earth-day" => &["Planted", "Sprouted", "Flourished"],
            "ramadan" => &["Reflected", "Shared", "Glimmered"],
            "eid" => &["Feasted", "Embraced", "Rejoiced"],
            "eid-al-adha" => &["Gathered", "Welcomed", "Hosted"],
            "pride" => &["Marched", "Strutted", "Shone"],
            "mid-autumn" => &["Moongazed", "Brewed", "Waxed"],
            "halloween" => &["Haunted", "Conjured", "Bewitched", "Spooked"],
            "diwali" => &["Glowed", "Kindled", "Illuminated"],
            "thanksgiving" => &["Simmered", "Roasted", "Basted"],
            "thanksgiving-ca" => &["Harvested", "Buttered", "Foraged"],
            "hanukkah" => &["Spun", "Flickered", "Fried"],
            "good-friday" => &["Paused", "Contemplated", "Stilled"],
            "early-may" => &["Danced", "Wove", "Garlanded"],
            "spring-bank" => &["Strolled", "Blossomed", "Fluttered"],
            "summer-bank" => &["Sailed", "Paddled", "Basked"],
            "bonfire-night" => &["Crackled", "Blazed", "Smouldered"],
            "canada-day" => &["Canoed", "Mapled", "Saluted"],
            "independence-day" => &["Grilled", "Sparkled", "Rocketed"],
            "kwanzaa" => &["Unified", "Honoured", "Uplifted"],
            "birthday" => &["Wished", "Partied", "Iced"],
            "anniversary" => &["Reminisced", "Cherished", "Treasured"],
            _ => self.motif.verbs(),
        }
    }
}

#[test]
fn completed_words_fit_the_terminal_and_spinners_stay_compact() {
    for theme in super::THEMES {
        let holiday = Holiday { design: theme.id, motif: theme.motif, ..Holiday::default() };
        assert!(!holiday.verbs().is_empty());
        for word in holiday.verbs() {
            assert!(word.len() >= 3 && word.bytes().all(|b| b.is_ascii_alphabetic()), "{word}");
        }
        for phrase in holiday.spinners() {
            assert!(!phrase.is_empty() && phrase.len() <= 30, "{phrase}");
        }
    }
}

#[test]
fn no_two_holidays_share_a_phrase() {
    let winter: serde_json::Value = serde_json::from_str(include_str!("../../assets/christmas.json")).unwrap();
    let mut seen = std::collections::HashMap::new();
    for list in [&winter["spinnerVerbs"]["verbs"], &winter["spinnerTipsOverride"]["tips"]] {
        for phrase in list.as_array().unwrap() {
            seen.insert(phrase.as_str().unwrap(), "christmas");
        }
    }
    for h in super::designs() {
        assert_eq!(h.quips().is_empty(), h.design == "christmas", "{}", h.design);
        for phrase in h.spinners().iter().chain(h.verbs()).chain(h.quips()).chain([&h.flyby_tip()]) {
            if let Some(other) = seen.insert(phrase, h.design) {
                panic!("{phrase:?} is used by {other} and {}", h.design);
            }
        }
    }
}
