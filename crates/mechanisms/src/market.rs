//! One daily market, shared by `posted_prices`, `adjusting_prices` and `planned_shopping`.

use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

use econlab_kernel::{EntityId, Random, Status, Tick, Value};
use econlab_model::Setup;

use crate::{
    Failure, OVERFLOW, Setting, active, check, commit, daily, integer,
    maths::chance,
    optional_text, set_whole, setting,
    share::{optional_whole, plan_draws, plan_ticks, planned_today, split, sum},
    text,
};

/// Where a seller's price comes from.
pub(crate) enum Price {
    /// One price for every seller.
    Posted(i64),
    /// The named property of each seller, which moves after the market by this percentage, which may be the seller's own.
    Own(&'static str, Setting),
    /// The named property of each seller, which the market only reads.
    Read(&'static str),
}

/// What one of the two daily markets trades, and at what price.
pub(crate) struct Market {
    pub(crate) buyers: String,
    pub(crate) sellers: String,
    pub(crate) resource: String,
    pub(crate) money: String,
    pub(crate) price: Price,
    /// A property capping what each buyer demands, besides what it can afford.
    pub(crate) wanted: Option<String>,
    /// The kind of event the market records.
    pub(crate) kind: &'static str,
    /// Households that each keep `known` links to sellers, if the buyers search.
    pub(crate) search: Option<Search>,
}

/// How buyers keep and change the sellers they know.
pub(crate) struct Search {
    /// The link entity type, with a `buyer` and a `seller` reference.
    pub(crate) link: String,
    /// How many sellers each buyer keeps links to.
    pub(crate) known: Setting,
    /// How far, in parts per million, a new seller's price must be below the old one's to switch.
    pub(crate) switch_ppm: i64,
    /// With price search, the chance in parts per million that a buyer looks at one seller, and
    /// the percentage the new price must be below the old; it replaces the switch step.
    pub(crate) price: Option<(i64, i64)>,
    /// The chance, in parts per million, that a buyer replaces a seller picked in proportion to its
    /// shortfall, and the link property holding that shortfall, if buyers search by quantity.
    pub(crate) quantity: Option<(i64, String)>,
    /// The seller property weighting the replacement draw, if any.
    pub(crate) weight: Option<String>,
    /// Added to every weight in the replacement draw.
    pub(crate) weight_offset: i64,
    /// The household property counting draws that fell back to uniform because every weight was 0.
    pub(crate) fallbacks: Option<String>,
    /// The replacement is uniform even with `weight`.
    pub(crate) uniform: bool,
    /// Ticks in the search period, if the switch and quantity search run only on its first tick.
    pub(crate) period: Option<u64>,
    /// The link property that adds up each tick's `shortfall`, restarted by each search.
    pub(crate) sum: Option<String>,
    /// Buyers visit one seller at a time, if set.
    pub(crate) sequence: Option<Sequence>,
    /// No labour market: the search is its own planning process, the market only reads the
    /// links, and there is no switch step.
    pub(crate) apart: bool,
}

/// Buyers who shop around in person, at most `visits` sellers a day, for a share of a plan.
pub(crate) struct Sequence {
    pub(crate) visits: usize,
    /// The household property with the period's planned quantity, in sub-units.
    pub(crate) plan: String,
    /// Sub-units in a whole good.
    pub(crate) scale: i64,
    /// Ticks in the plan's period.
    pub(crate) ticks: u64,
    /// A buyer stops once it has bought this percentage of the day's plan.
    pub(crate) stop_percent: i64,
    /// The seller property that records the units asked of the seller this tick.
    pub(crate) requested: Option<String>,
    /// The seller property that records the units the seller sold this tick.
    pub(crate) sold: Option<String>,
    /// The link property that records the units asked at that seller and not got this tick.
    pub(crate) shortfall: Option<String>,
    /// Whether each visit is an independent draw, so a seller may be visited twice.
    pub(crate) replacement: bool,
    /// Whether buyers eat what they bought, right after buying.
    pub(crate) eat: bool,
}

impl Sequence {
    /// The whole goods buyer `id` plans for this tick, from the period's `draws`.
    fn today(&self, tick: &Tick<'_>, draws: &Random, id: EntityId) -> Result<i64, Failure> {
        planned_today(
            tick,
            draws,
            tick.number(),
            id,
            &self.plan,
            self.ticks,
            self.scale,
        )
    }
}

/// Draws an index in proportion to `weights`, walking their cumulative sum in the order given
/// (protocol 8.6): one draw from 0 to the total less 1. None if every weight is 0.
fn walk(draw: &mut Random, weights: &[i64]) -> Result<Option<usize>, Failure> {
    let total = weights
        .iter()
        .try_fold(0i64, |a, w| a.checked_add(*w))
        .ok_or(OVERFLOW)?;
    if total == 0 {
        return Ok(None);
    }
    let mut u = draw.between(0, total - 1)?;
    Ok(weights.iter().position(|w| {
        u -= w;
        u < 0
    }))
}

/// The seller a buyer replaces one with: drawn from `unknown` in proportion to the `weight`
/// property by the walk, or equally likely without one. True if every weight was 0, so the draw
/// fell back to uniform.
fn replacement(
    tick: &Tick<'_>,
    draw: &mut Random,
    unknown: &[&EntityId],
    weight: Option<&String>,
    offset: i64,
) -> Result<(EntityId, bool), Failure> {
    let weighted = match weight {
        Some(name) => {
            let by_weight = unknown
                .iter()
                .map(|s| {
                    integer(tick, **s, name)?
                        .checked_add(offset)
                        .ok_or(OVERFLOW.into())
                })
                .collect::<Result<Vec<_>, Failure>>()?;
            walk(draw, &by_weight)?
        }
        None => None,
    };
    Ok(match weighted {
        Some(i) => (*unknown[i], false),
        None => (
            *unknown[draw.between(0, unknown.len() as i64 - 1)? as usize],
            weight.is_some(),
        ),
    })
}

/// Commits one `search` transaction: each buyer in `fell` has its `fallbacks` property, if
/// named, raised by one, and each move rewrites a link's seller, in `linked` too.
fn commit_search(
    tick: &mut Tick<'_>,
    linked: &mut BTreeMap<EntityId, Vec<(EntityId, EntityId)>>,
    fallbacks: Option<&String>,
    fell: &[&EntityId],
    moves: Vec<(&EntityId, EntityId, EntityId)>,
) -> Result<(), Failure> {
    let mut counts = vec![];
    if let Some(name) = fallbacks {
        for buyer in fell {
            let n = integer(tick, **buyer, name)?
                .checked_add(1)
                .ok_or(OVERFLOW)?;
            counts.push((**buyer, name, n));
        }
    }
    let mut tx = tick.begin("search", None, &[], &[])?;
    for (buyer, name, n) in counts {
        set_whole(&mut tx, buyer, name, n)?;
    }
    for (buyer, id, seller) in moves {
        tx.set_property(id, "seller", Value::Reference(seller))?;
        for l in linked.get_mut(buyer).into_iter().flatten() {
            if l.0 == id {
                l.1 = seller;
            }
        }
    }
    commit(tx)
}

/// The sellers of one buyer's links, sorted for `binary_search`.
fn sellers_of(mine: &[(EntityId, EntityId)]) -> Vec<EntityId> {
    let mut known: Vec<_> = mine.iter().map(|l| l.1).collect();
    known.sort_unstable();
    known
}

/// For each buyer, its links as (link entity, seller).
fn links_of(tick: &Tick<'_>, link: &str) -> BTreeMap<EntityId, Vec<(EntityId, EntityId)>> {
    let end = |id, name| match tick.property(id, name) {
        Ok(Value::Reference(to)) => Some(to),
        _ => None,
    };
    let mut flat: Vec<_> = tick
        .living(link)
        .filter_map(|id| Some((end(id, "buyer")?, id, end(id, "seller")?)))
        .collect();
    // Stable, so a buyer's links stay in the order they were read; each Vec is then sized once.
    flat.sort_by_key(|l| l.0);
    flat.chunk_by(|a, b| a.0 == b.0)
        .map(|run| (run[0].0, run.iter().map(|l| (l.1, l.2)).collect()))
        .collect()
}

/// The search of an `apart` market, run in planning: tops up and moves the buyers' links.
pub(crate) fn search_links(tick: &mut Tick<'_>, market: &Market) -> Result<(), Failure> {
    if let (Some(search), Price::Own(property, _) | Price::Read(property)) =
        (&market.search, &market.price)
    {
        let buyers = active(tick, &market.buyers);
        let sellers = active(tick, &market.sellers);
        find_sellers(tick, search, property, &buyers, &sellers)?;
    }
    Ok(())
}

/// Ends the surplus of each buyer with more than `known` links to active sellers, keeping a random
/// `known` of them (a shuffle keyed to the buyer). Gives each buyer with fewer than `known` links
/// to active sellers new links to sellers it does not know, drawn by a shuffle keyed to the buyer,
/// until it has that many or knows them all.
/// Then each buyer draws one unknown active seller and one known seller, and moves that link to
/// the new seller if its `price` is low enough. Returns the links of each buyer, as (link entity, seller).
fn find_sellers(
    tick: &mut Tick<'_>,
    search: &Search,
    price: &str,
    buyers: &[EntityId],
    sellers: &[EntityId],
) -> Result<BTreeMap<EntityId, Vec<(EntityId, EntityId)>>, Failure> {
    let Search {
        link,
        known,
        switch_ppm,
        price: searching,
        quantity,
        weight,
        weight_offset,
        fallbacks,
        uniform,
        period,
        sum,
        apart,
        ..
    } = search;
    let mut linked = links_of(tick, link);
    let mut open = sellers.to_vec();
    open.sort_unstable();
    // What each link fell short by, read before any link is rewritten; sorted by link.
    let mut short = vec![];
    if let Some((_, name)) = quantity {
        for (id, seller) in linked.values().flatten() {
            if open.binary_search(seller).is_ok() {
                short.push((*id, integer(tick, *id, sum.as_ref().unwrap_or(name))?));
            }
        }
        short.sort_unstable_by_key(|s| s.0);
    }
    let stream = tick.random("search");
    // A buyer over `known` links to active sellers keeps a random `known` of them, ends the rest.
    let mut surplus = vec![];
    for buyer in buyers {
        let keep = usize::try_from(known.of(tick, *buyer)?)?;
        let mine = linked.entry(*buyer).or_default();
        let mut active: Vec<_> = mine
            .iter()
            .filter(|l| open.binary_search(&l.1).is_ok())
            .collect();
        if active.len() > keep {
            active.sort_by_key(|l| (l.1, l.0));
            stream.for_entity(*buyer).split(4).shuffle(&mut active);
            surplus.extend(active.split_off(keep).into_iter().map(|l| (*buyer, l.0)));
        }
    }
    if !surplus.is_empty() {
        let mut tx = tick.begin("search", None, &[], &[])?;
        for (buyer, id) in surplus {
            tx.set_status(id, Status::Ended)?;
            linked.entry(buyer).or_default().retain(|l| l.0 != id);
        }
        commit(tx)?;
    }
    let mut new = vec![];
    for buyer in buyers {
        let mine = linked.entry(*buyer).or_default();
        let known_to = sellers_of(mine);
        let have = sellers
            .iter()
            .filter(|s| known_to.binary_search(s).is_ok())
            .count();
        let want = usize::try_from(known.of(tick, *buyer)?)?.saturating_sub(have);
        if want == 0 {
            continue; // for_entity is a fresh stream per call, so skipping the shuffle changes no draw
        }
        let mut unknown: Vec<_> = sellers
            .iter()
            .filter(|s| known_to.binary_search(s).is_err())
            .collect();
        stream.for_entity(*buyer).shuffle(&mut unknown);
        // Dead links, whose seller has closed, are reused before new ones are created.
        let mut dead = mine
            .iter()
            .filter(|l| open.binary_search(&l.1).is_err())
            .map(|l| l.0);
        new.extend(
            unknown
                .into_iter()
                .take(want)
                .map(|s| (*buyer, *s, dead.next())),
        );
    }
    if !new.is_empty() {
        let mut tx = tick.begin("search", None, &[], &[])?;
        for (buyer, seller, dead) in new {
            let mine = linked.entry(buyer).or_default();
            if let Some(id) = dead {
                tx.set_property(id, "seller", Value::Reference(seller))?;
                if let Some(name) = sum {
                    set_whole(&mut tx, id, name, 0)?;
                }
                mine.iter_mut()
                    .filter(|l| l.0 == id)
                    .for_each(|l| l.1 = seller);
            } else {
                let values = [
                    ("buyer", Value::Reference(buyer)),
                    ("seller", Value::Reference(seller)),
                ];
                let id = tx.create_entity(link, &values)?;
                tx.set_status(id, Status::Active)?;
                mine.push((id, seller));
            }
        }
        commit(tx)?;
    }
    if period.is_some_and(|ticks| (tick.number() - 1) % ticks != 0) {
        return Ok(linked);
    }
    let mut switches = vec![];
    let mut fell: Vec<&EntityId> = vec![];
    let mut rewritten = BTreeSet::new();
    // An apart market has no switch step, only the price search.
    for buyer in buyers.iter().filter(|_| !*apart || searching.is_some()) {
        let mine = &linked[buyer];
        let known_to = sellers_of(mine);
        let unknown: Vec<_> = sellers
            .iter()
            .filter(|s| known_to.binary_search(s).is_err())
            .collect();
        if unknown.is_empty() || mine.is_empty() {
            continue;
        }
        // Another stream than the top-up's, so the two draws do not repeat each other.
        let mut draw = stream
            .for_entity(*buyer)
            .split(if searching.is_some() { 3 } else { 1 });
        if let Some((ppm, _)) = searching
            && !chance(&mut draw, *ppm, 1_000_000)?
        {
            continue;
        }
        let (new, fall) = replacement(
            tick,
            &mut draw,
            &unknown,
            weight.as_ref().filter(|_| searching.is_some()),
            *weight_offset,
        )?;
        let fall = fall.then_some(buyer);
        let (old_link, old) = mine[draw.between(0, mine.len() as i64 - 1)? as usize];
        let (p_new, p_old) = (integer(tick, new, price)?, integer(tick, old, price)?);
        let better = match searching {
            Some((_, percent)) => {
                i128::from(p_new) * 100 <= i128::from(p_old) * i128::from(100 - percent)
            }
            None => {
                i128::from(p_new) * 1_000_000
                    < i128::from(p_old) * i128::from(1_000_000 - switch_ppm)
            }
        };
        fell.extend(fall);
        if better {
            switches.push((buyer, old_link, new));
            rewritten.insert(old_link);
        }
    }
    if !switches.is_empty() || !fell.is_empty() {
        commit_search(tick, &mut linked, fallbacks.as_ref(), &fell, switches)?;
    }
    if let Some((ppm, _)) = quantity {
        // Uniform replacement ignores the weights, so no draw falls back.
        let weight = weight.as_ref().filter(|_| !uniform);
        let mut moves = vec![];
        let mut fell: Vec<&EntityId> = vec![];
        for buyer in buyers {
            let mine = &linked[buyer];
            let weights: Vec<_> = mine
                .iter()
                .map(|l| match rewritten.contains(&l.0) {
                    true => 0,
                    false => short
                        .binary_search_by_key(&l.0, |s| s.0)
                        .map_or(0, |at| short[at].1),
                })
                .collect();
            let known_to = sellers_of(mine);
            let unknown: Vec<_> = sellers
                .iter()
                .filter(|s| known_to.binary_search(s).is_err())
                .collect();
            if unknown.is_empty() {
                continue;
            }
            // Splits of the buyer's stream: top-up 0, switch 1, quantity search 2, price search 3,
            // surplus drop 4.
            let mut draw = stream.for_entity(*buyer).split(2);
            let mut order: Vec<_> = (0..mine.len()).collect();
            order.sort_by_key(|i| mine[*i].1);
            let by_id: Vec<_> = order.iter().map(|i| weights[*i]).collect();
            let Some(picked) = walk(&mut draw, &by_id)? else {
                continue;
            };
            let picked = order[picked];
            if !chance(&mut draw, *ppm, 1_000_000)? {
                continue;
            }
            let (new, fall) = replacement(tick, &mut draw, &unknown, weight, *weight_offset)?;
            fell.extend(fall.then_some(buyer));
            moves.push((buyer, mine[picked].0, new));
        }
        if !moves.is_empty() || !fell.is_empty() {
            commit_search(tick, &mut linked, fallbacks.as_ref(), &fell, moves)?;
        }
    }
    if let Some(name) = sum {
        let mut tx = tick.begin("search", None, &[], &[])?;
        for (id, _) in linked.values().flatten() {
            set_whole(&mut tx, *id, name, 0)?;
        }
        commit(tx)?;
    }
    Ok(linked)
}

/// One day's market: `sellers` offer all they hold of `resource`; `buyers` demand what they can
/// afford (and no more than their `wanted` property, if given). Sellers are grouped by price and
/// the groups trade from the cheapest. In a group the smaller side trades in full, the other is
/// rationed by chance, and all goods and money change hands in one transaction.
pub(crate) fn market(tick: &mut Tick<'_>, market: &Market) -> Result<(), Failure> {
    let Market {
        buyers: buyer_type,
        sellers: seller_type,
        resource,
        money,
        price,
        wanted,
        kind,
        search,
    } = market;
    let (mut buyers, mut cash, mut left) = (vec![], vec![], vec![]);
    for id in active(tick, buyer_type) {
        buyers.push(id);
        cash.push(integer(tick, id, money)?);
        left.push(match wanted {
            Some(wanted) => integer(tick, id, wanted)?,
            None => i64::MAX,
        });
    }
    // Sellers with something to offer: (price, seller, offer), cheapest first, ties by identifier.
    let mut sellers: Vec<(i64, EntityId, i64)> = vec![];
    let open = active(tick, seller_type);
    for id in open.iter().copied() {
        let offer = tick.stock(id, resource)?;
        if offer > 0 {
            let price = match price {
                Price::Posted(price) => *price,
                Price::Own(property, _) | Price::Read(property) => integer(tick, id, property)?,
            };
            sellers.push((price, id, offer));
        }
    }
    let mut open_sorted = open.clone();
    open_sorted.sort_unstable();
    let known = match (search, price) {
        (Some(search), _) if search.apart => Some(links_of(tick, &search.link)),
        (Some(search), Price::Own(property, _) | Price::Read(property)) => {
            Some(find_sellers(tick, search, property, &buyers, &open)?)
        }
        _ => None,
    };
    // Stable, so equal prices stay in identifier order.
    sellers.sort_by_key(|seller| seller.0);
    // Each seller's place in `sellers`, sorted by seller for `binary_search`.
    let mut place: Vec<(EntityId, usize)> = sellers
        .iter()
        .enumerate()
        .map(|(at, s)| (s.1, at))
        .collect();
    place.sort_unstable();
    let place_of = |id: EntityId| {
        place
            .binary_search_by_key(&id, |p| p.0)
            .ok()
            .map(|i| place[i].1)
    };

    let mut rationing = tick.random("rationing");
    let mut income = vec![0i64; sellers.len()];
    let mut sold = vec![0i64; sellers.len()];
    let mut trades: Vec<(EntityId, EntityId, i64)> = vec![];
    // Units asked of each seller this tick, after the buyer's cap, unmet included.
    let mut asked: BTreeMap<EntityId, i64> = BTreeMap::new();
    // Units asked and not got on each link this tick.
    let mut short: BTreeMap<EntityId, i64> = BTreeMap::new();
    if let Some(known) = &known {
        // One buyer at a time, in the order they are served, from its known sellers, cheapest first.
        let mut order: Vec<usize> = (0..buyers.len()).collect();
        tick.random("service").shuffle(&mut order);
        let sequence = search.as_ref().and_then(|s| s.sequence.as_ref());
        let visiting = tick.random("visits");
        let plan = sequence.map(|s| plan_draws(tick, s.ticks));
        for b in order {
            let links = known.get(&buyers[b]).map_or(&[][..], Vec::as_slice);
            let mine: Vec<EntityId> = links.iter().map(|l| l.1).collect();
            // Each stop is (seller, its price, its place in `sellers` if it has stock).
            let mut route: Vec<(EntityId, i64, Option<usize>)> = vec![];
            let mut day = 0;
            if let Some(sequence) = sequence {
                // Each known active seller once, in a fresh shuffle: a seller with nothing
                // still takes up a visit.
                let mut visited: Vec<EntityId> = mine
                    .iter()
                    .copied()
                    .filter(|s| open_sorted.binary_search(s).is_ok())
                    .collect();
                let mut draw = visiting.for_entity(buyers[b]);
                if sequence.replacement {
                    let from = std::mem::take(&mut visited);
                    for _ in (0..sequence.visits).filter(|_| !from.is_empty()) {
                        visited.push(from[draw.between(0, from.len() as i64 - 1)? as usize]);
                    }
                } else {
                    draw.shuffle(&mut visited);
                    visited.truncate(sequence.visits);
                }
                for id in visited {
                    let at = place_of(id);
                    let price = match (at, price) {
                        (Some(at), _) => sellers[at].0,
                        (None, Price::Posted(price)) => *price,
                        (None, Price::Own(property, _) | Price::Read(property)) => {
                            integer(tick, id, property)?
                        }
                    };
                    route.push((id, price, at));
                }
                day = sequence.today(
                    tick,
                    plan.as_ref().expect("a sequence has plan draws"),
                    buyers[b],
                )?;
                left[b] = day;
            } else {
                // Cheapest first.
                let mut ats: Vec<usize> = mine.iter().filter_map(|s| place_of(*s)).collect();
                ats.sort_unstable();
                ats.dedup();
                route.extend(
                    ats.into_iter()
                        .map(|at| (sellers[at].1, sellers[at].0, Some(at))),
                );
            }
            for (id, price, at) in route {
                if let Some(sequence) = sequence
                    && 100 * i128::from(day - left[b])
                        >= i128::from(sequence.stop_percent) * i128::from(day)
                {
                    break;
                }
                let ask = (cash[b] / price).min(left[b]);
                let amount = at.map_or(0, |at| ask.min(sellers[at].2 - sold[at]));
                let total = asked.entry(id).or_default();
                *total = total.checked_add(ask).ok_or(OVERFLOW)?;
                if let Some(link) = links.iter().find(|l| l.1 == id) {
                    let total = short.entry(link.0).or_default();
                    *total = total.checked_add(ask - amount).ok_or(OVERFLOW)?;
                }
                // A seller with nothing in stock was asked but cannot supply.
                let Some(at) = at else { continue };
                if amount > 0 {
                    let cost = amount.checked_mul(price).ok_or(OVERFLOW)?;
                    cash[b] = cash[b].checked_sub(cost).ok_or(OVERFLOW)?;
                    left[b] -= amount;
                    income[at] = income[at].checked_add(cost).ok_or(OVERFLOW)?;
                    sold[at] += amount;
                    trades.push((id, buyers[b], amount));
                }
            }
        }
    } else {
        let mut start = 0;
        while start < sellers.len() {
            let price = sellers[start].0;
            let end = start + sellers[start..].iter().take_while(|s| s.0 == price).count();
            let mut demands: Vec<i64> = cash
                .iter()
                .zip(&left)
                .map(|(cash, left)| (cash / price).min(*left))
                .collect();
            let demanded = sum(&demands)?;
            // Cash only falls and prices only rise from here, so nobody can buy more.
            if demanded == 0 {
                break;
            }
            let mut offers: Vec<i64> = sellers[start..end].iter().map(|s| s.2).collect();
            let offered = sum(&offers)?;
            // Only the larger side is rationed, by one draw below its total.
            if demanded > offered {
                let u = rationing.between(0, demanded - 1)?;
                demands = split(&demands, offered, u);
            } else if offered > demanded {
                let u = rationing.between(0, offered - 1)?;
                offers = split(&offers, demanded, u);
            }
            // Both sides now trade everything left, at the group's price.
            let (mut b, mut s) = (0, 0);
            while b < buyers.len() && s < offers.len() {
                let amount = demands[b].min(offers[s]);
                if amount > 0 {
                    let cost = amount.checked_mul(price).ok_or(OVERFLOW)?;
                    cash[b] = cash[b].checked_sub(cost).ok_or(OVERFLOW)?;
                    left[b] -= amount;
                    income[start + s] = income[start + s].checked_add(cost).ok_or(OVERFLOW)?;
                    sold[start + s] += amount;
                    trades.push((sellers[start + s].1, buyers[b], amount));
                }
                demands[b] -= amount;
                offers[s] -= amount;
                if demands[b] == 0 {
                    b += 1;
                }
                if offers[s] == 0 {
                    s += 1;
                }
            }
            start = end;
        }
    }
    if let Some(sequence) = search.as_ref().and_then(|s| s.sequence.as_ref())
        && (sequence.requested.is_some() || sequence.sold.is_some() || sequence.shortfall.is_some())
    {
        let mut tx = tick.begin("request", None, &[], &[])?;
        if let Some(requested) = &sequence.requested {
            for id in &open {
                set_whole(&mut tx, *id, requested, asked.get(id).copied().unwrap_or(0))?;
            }
        }
        if let Some(property) = &sequence.sold {
            let units: BTreeMap<EntityId, i64> = sellers
                .iter()
                .map(|s| s.1)
                .zip(sold.iter().copied())
                .collect();
            for id in &open {
                set_whole(&mut tx, *id, property, units.get(id).copied().unwrap_or(0))?;
            }
        }
        if let (Some(shortfall), Some(known)) = (&sequence.shortfall, &known) {
            for link in buyers.iter().filter_map(|b| known.get(b)).flatten() {
                let units = short.get(&link.0).copied().unwrap_or(0);
                set_whole(&mut tx, link.0, shortfall, units)?;
                if let Some(sum) = search.as_ref().and_then(|s| s.sum.as_ref()) {
                    let total = integer(&tx, link.0, sum)?;
                    set_whole(
                        &mut tx,
                        link.0,
                        sum,
                        total.checked_add(units).ok_or(OVERFLOW)?,
                    )?;
                }
            }
        }
        commit(tx)?;
    }
    if !trades.is_empty() {
        let mut tx = tick.begin(kind, None, &[], &[])?;
        for (id, after) in buyers.iter().zip(&cash) {
            set_whole(&mut tx, *id, money, *after)?;
        }
        for ((_, id, _), income) in sellers.iter().zip(&income) {
            let held = integer(&tx, *id, money)?;
            set_whole(
                &mut tx,
                *id,
                money,
                held.checked_add(*income).ok_or(OVERFLOW)?,
            )?;
        }
        let mut bought: BTreeMap<EntityId, i64> = BTreeMap::new();
        for (seller, buyer, amount) in trades {
            tx.transfer(seller, buyer, resource, amount)?;
            *bought.entry(buyer).or_default() += amount;
        }
        commit(tx)?;
        if search
            .as_ref()
            .and_then(|s| s.sequence.as_ref())
            .is_some_and(|s| s.eat)
        {
            // Only what was bought today: processes keep no state, so this cannot wait for the
            // consumption phase.
            let mut tx = tick.begin("consume", None, &[], &[])?;
            for (buyer, amount) in bought {
                tx.remove(buyer, resource, amount)?;
            }
            commit(tx)?;
        }
    }

    if let Price::Own(property, percent) = price {
        // Sellers that sold out rise by one step, the others fall by one. The step is the price
        // times the percentage, rounded down, plus 1 with the chance of the fraction left over,
        // so low prices still move by different percentages; at least 1 unless the percentage is 0.
        // Each seller draws from its own stream, so its step does not depend on the other sellers.
        let draw = tick.random("reprice");
        let mut tx = tick.begin("reprice", None, &[], &[])?;
        for ((price, id, offer), sold) in sellers.iter().zip(&sold) {
            let percent = percent.of(&tx, *id)?;
            let product = i128::from(*price) * i128::from(percent);
            let mut step = i64::try_from(product / 100)?;
            if product % 100 != 0
                && draw.for_entity(*id).between(0, 99)? < i64::try_from(product % 100)?
            {
                step = step.checked_add(1).ok_or(OVERFLOW)?;
            }
            let step = step.max(i64::from(percent > 0));
            let next = if sold == offer {
                price.checked_add(step).ok_or(OVERFLOW)?
            } else {
                price.saturating_sub(step).max(1)
            };
            set_whole(&mut tx, *id, property, next)?;
        }
        commit(tx)?;
    }
    Ok(())
}

impl Price {
    /// The property each seller keeps its price in, if it has its own.
    fn own(&self) -> Option<&'static str> {
        match self {
            Price::Posted(_) => None,
            Price::Own(property, _) | Price::Read(property) => Some(property),
        }
    }
}

/// Installs the two daily markets, `labour` in planning and `goods` in allocation, with the
/// prices `hire` and `sell`; without `hire`, only the goods market, whose sellers' prices are
/// read, never moved. Own prices live in the `wage` of households and the `price` of
/// producers, which must be required, mutable whole numbers with a minimum of exactly 1; read
/// prices need a minimum of at least 1 and no more.
pub(crate) fn install(
    setup: &mut Setup<'_>,
    hire: Option<Price>,
    sell: Price,
) -> Result<(), Failure> {
    setup.declare_events(if hire.is_some() {
        &["hire", "sell", "reprice"][..]
    } else {
        &["sell"]
    });
    let household = text(setup, "household")?;
    let producer = text(setup, "producer")?;
    let labour = hire.as_ref().map(|_| text(setup, "labour")).transpose()?;
    let good = text(setup, "good")?;
    let money = text(setup, "money")?;
    let (wage, price) = (hire.as_ref().and_then(Price::own), sell.own());
    let hiring = hire.as_ref().and_then(|_| optional_text(setup, "hiring"));
    let link = optional_text(setup, "link");
    if link.is_some() {
        setup.declare_events(&["search"]);
    } else {
        for name in [
            "known",
            "switch_ppm",
            "price_search_ppm",
            "switch_percent",
            "visits",
        ] {
            if matches!(setup.parameter(name), Some(value) if *value != Value::Null) {
                return Err(format!("parameter {name} needs the parameter link").into());
            }
        }
    }
    let plan = optional_text(setup, "plan");
    let requested = optional_text(setup, "requested");
    let sold_property = optional_text(setup, "sold");
    let shortfall = optional_text(setup, "shortfall");
    let others = wage
        .into_iter()
        .chain(price)
        .chain(["wanted"])
        .chain(plan.as_deref());
    for set_by_module in others.chain(hiring.as_deref()) {
        if money == set_by_module {
            return Err(format!("parameter money names the property {money}").into());
        }
    }
    for (name, property) in [("requested", &requested), ("sold", &sold_property)] {
        if let Some(property) = property {
            let taken = [Some(&money[..]), price, hiring.as_deref()];
            if taken.contains(&Some(property)) {
                return Err(format!("parameter {name} names the property {property}, which the module uses for something else").into());
            }
        }
    }
    if sold_property.is_some() && sold_property == requested {
        return Err("parameter sold names the same property as requested".into());
    }
    let sequence = match (&link, setup.parameter("visits")) {
        (Some(_), Some(Value::Integer(visits))) => {
            let visits = usize::try_from(*visits)?;
            let plan = plan
                .clone()
                .ok_or("parameter visits needs the parameter plan")?;
            let every = optional_text(setup, "plan_period")
                .ok_or("parameter visits needs the parameter plan_period")?;
            let scale = optional_whole(setup, "plan_scale", 1);
            let ticks = plan_ticks(setup, &every, scale)?;
            Some(Sequence {
                visits,
                plan,
                scale,
                ticks,
                stop_percent: optional_whole(setup, "stop_percent", 100),
                requested: requested.clone(),
                sold: sold_property.clone(),
                shortfall: shortfall.clone(),
                eat: matches!(setup.parameter("eat"), Some(Value::Boolean(true))),
                replacement: matches!(setup.parameter("replacement"), Some(Value::Boolean(true))),
            })
        }
        _ => None,
    };
    if sequence.is_none() {
        for name in ["plan", "plan_period", "plan_scale", "stop_percent"] {
            if matches!(setup.parameter(name), Some(value) if *value != Value::Null) {
                return Err(format!("parameter {name} needs the parameter visits").into());
            }
        }
        let replaced = matches!(setup.parameter("replacement"), Some(Value::Boolean(true)));
        for (name, set) in [
            ("requested", requested.is_some()),
            ("sold", sold_property.is_some()),
            ("shortfall", shortfall.is_some()),
            ("replacement", replaced),
            (
                "eat",
                matches!(setup.parameter("eat"), Some(Value::Boolean(true))),
            ),
        ] {
            if set {
                return Err(format!("parameter {name} needs the parameter visits").into());
            }
        }
    }
    if setup.parameter("eat") == Some(&Value::Boolean(true)) {
        setup.declare_events(&["consume"]);
    }
    if requested.is_some() || sold_property.is_some() || shortfall.is_some() {
        setup.declare_events(&["request"]);
    }
    let world = setup.world();
    let mut households = vec![&money[..]];
    households.extend(wage);
    let mut used = vec![&money[..]];
    used.extend(price);
    used.extend(requested.as_deref());
    used.extend(sold_property.as_deref());
    used.extend(hiring.as_deref());
    // The market moves only the prices it owns.
    let mut set = vec![&money[..]];
    set.extend(price.filter(|_| matches!(sell, Price::Own(..))));
    set.extend(requested.as_deref());
    set.extend(sold_property.as_deref());
    // Sequential buyers read their plan, not `wanted`.
    let read = match &sequence {
        Some(sequence) => &sequence.plan,
        None => "wanted",
    };
    check::entity_type(
        world,
        &household,
        &[&[read][..], &households].concat(),
        &households,
    )?;
    check::entity_type(world, &producer, &used, &set)?;
    for (name, own) in [(&household, wage), (&producer, price)] {
        match (own, &sell) {
            (Some(property), Price::Read(_)) if name == &producer => {
                check::at_least(world, name, property, 1)?;
            }
            (Some(property), _) => check::minimum(world, name, property, 1)?,
            _ => {}
        }
    }
    if let Some(link) = &link {
        check::reference(world, link, "buyer")?;
        check::reference(world, link, "seller")?;
        let set: Vec<&str> = shortfall.as_deref().into_iter().collect();
        check::entity_type(world, link, &set, &set)?;
    }
    check::transferable(world, &good)?;
    check::different("type", ("household", &household), ("producer", &producer))?;
    let hire = match (hire, labour) {
        (Some(price), Some(labour)) => {
            check::transferable(world, &labour)?;
            check::different("resource", ("labour", &labour), ("good", &good))?;
            Some(Market {
                buyers: producer.clone(),
                sellers: household.clone(),
                resource: labour,
                money: money.clone(),
                price,
                wanted: hiring,
                kind: "hire",
                search: None,
            })
        }
        _ => None,
    };
    // Without a labour market, the search has a planning process of its own.
    let apart = hire.is_none();
    let quantity = match setup.parameter("quantity_search_ppm") {
        Some(Value::Integer(ppm)) => Some((
            *ppm,
            shortfall
                .clone()
                .ok_or("parameter quantity_search_ppm needs the parameter shortfall")?,
        )),
        _ => None,
    };
    if setup
        .parameter("price_search_ppm")
        .is_none_or(|v| *v == Value::Null)
        && matches!(setup.parameter("switch_percent"), Some(value) if *value != Value::Null)
    {
        return Err("parameter switch_percent needs the parameter price_search_ppm".into());
    }
    if matches!(setup.parameter("price_search_ppm"), Some(Value::Integer(_)))
        && matches!(setup.parameter("switch_ppm"), Some(Value::Integer(_)))
    {
        return Err(
            "parameter switch_ppm is refused together with the parameter price_search_ppm".into(),
        );
    }
    let price = match setup.parameter("price_search_ppm") {
        Some(Value::Integer(ppm)) => Some((*ppm, optional_whole(setup, "switch_percent", 0))),
        _ => None,
    };
    let weight = optional_text(setup, "search_weight");
    if let Some(name) = &weight {
        if quantity.is_none() && price.is_none() {
            return Err("parameter search_weight needs the parameter quantity_search_ppm or price_search_ppm".into());
        }
        check::entity_type(setup.world(), &producer, &[name], &[])?;
    }
    let weight_offset = optional_whole(setup, "search_weight_offset", 0);
    if weight.is_none()
        && matches!(
            setup.parameter("search_weight_offset"),
            Some(Value::Integer(_))
        )
    {
        return Err("parameter search_weight_offset needs the parameter search_weight".into());
    }
    let fallbacks = optional_text(setup, "fallbacks");
    if let Some(name) = &fallbacks {
        if weight.is_none() {
            return Err("parameter fallbacks needs the parameter search_weight".into());
        }
        let taken = [Some(&money[..]), wage, Some("wanted"), plan.as_deref()];
        if taken.contains(&Some(name)) {
            return Err(format!("parameter fallbacks names the property {name}, which the module uses for something else").into());
        }
        check::entity_type(setup.world(), &household, &[name], &[name])?;
    }
    let uniform = matches!(
        setup.parameter("uniform_replacement"),
        Some(Value::Boolean(true))
    );
    if uniform && quantity.is_none() {
        return Err("parameter uniform_replacement needs the parameter quantity_search_ppm".into());
    }
    let period =
        match optional_text(setup, "search_period") {
            None => None,
            Some(_) if link.is_none() => {
                return Err("parameter search_period needs the parameter link".into());
            }
            Some(every) => Some(setup.ticks(&every).filter(|ticks| *ticks > 0).ok_or_else(
                || {
                    format!(
                        "parameter search_period {every} is not a unit or period of the calendar"
                    )
                },
            )?),
        };
    let sum = optional_text(setup, "shortfall_sum");
    if let Some(name) = &sum {
        let (Some(link), Some(_)) = (&link, period) else {
            return Err("parameter shortfall_sum needs the parameter search_period".into());
        };
        if shortfall.as_ref().is_none_or(|short| short == name) {
            return Err(
                "parameter shortfall_sum needs the parameter shortfall, and a different property"
                    .into(),
            );
        }
        check::entity_type(setup.world(), link, &[name], &[name])
            .map_err(|e| format!("parameter shortfall_sum: {e}"))?;
    } else if period.is_some() && quantity.is_some() {
        return Err(
            "parameter search_period with quantity_search_ppm needs the parameter shortfall_sum"
                .into(),
        );
    }
    let search = match link {
        Some(link) => Some(Search {
            link,
            known: setting(setup, "known", &household)?,
            price,
            switch_ppm: match setup.parameter("switch_ppm") {
                Some(Value::Integer(ppm)) => *ppm,
                _ => 0,
            },
            quantity,
            weight,
            weight_offset,
            fallbacks,
            uniform,
            period,
            sum,
            sequence,
            apart,
        }),
        None => None,
    };
    let sequenced = search.as_ref().is_some_and(|s| s.sequence.is_some());
    let sell = Market {
        buyers: household,
        sellers: producer,
        resource: good,
        money,
        price: sell,
        wanted: (!sequenced).then(|| "wanted".to_string()),
        kind: "sell",
        search,
    };
    if let Some(hire) = hire {
        setup.add_process(daily("labour", "planning", move |tick| market(tick, &hire)));
    }
    let sell = Rc::new(sell);
    if apart {
        let sell = Rc::clone(&sell);
        setup.add_process(daily("search", "planning", move |tick| {
            search_links(tick, &sell)
        }));
    }
    setup.add_process(daily("goods", "allocation", move |tick| {
        market(tick, &sell)
    }));
    Ok(())
}
