//! The two markets of `adjusting_prices`: each seller's own price.

use econlab_kernel::Value;
use econlab_model::Model;

mod common;
use common::{adjusting_manifest, kinds, market_modules, money_of, transfers};

#[test]
fn buyers_buy_from_the_cheapest_shop_first_and_nobody_changes_a_price_at_zero_percent() {
    // Households 1 and 2; the shop at 3 is created before the shop at 2, 4 loaves each.
    let households = [(3, 20, 0, 1), (3, 6, 0, 1)];
    let shops = [(0, 4, 3), (0, 4, 2)];
    for seed in 0..8 {
        let manifest = adjusting_manifest((0, 0), seed, &households, &shops);
        let mut model = Model::start(manifest, &market_modules()).unwrap();
        let ids: Vec<_> = model.world().entity_ids().collect();
        model.step().unwrap();
        let events = model.take_events();
        let (h1, h2, dear, cheap) = (ids[0], ids[1], ids[2], ids[3]);
        let bought = |from, to| {
            transfers(&events, 1, "sell")
                .iter()
                .filter(|t| t.0 == from && t.1 == to)
                .map(|t| t.3)
                .sum::<i64>()
        };
        assert_eq!(bought(cheap, h1), 2, "seed {seed}");
        assert_eq!(bought(cheap, h2), 2, "seed {seed}");
        assert_eq!(bought(dear, h1), 1, "seed {seed}");
        assert_eq!(bought(dear, h2), 0, "seed {seed}");
        let world = model.world();
        assert_eq!([money_of(world, h1), money_of(world, h2)], [13, 2]);
        assert_eq!([money_of(world, cheap), money_of(world, dear)], [8, 3]);
        assert_eq!(world.stock(cheap, "bread"), Ok(0));
        assert_eq!(world.stock(dear, "bread"), Ok(3));
        assert_eq!(
            kinds(&events, 1).iter().filter(|k| **k == "sell").count(),
            1
        );
        assert!(!kinds(&events, 1).contains(&"reprice"));
        assert_eq!(world.property(dear, "price"), Ok(Value::Integer(3)));
        assert_eq!(world.property(cheap, "price"), Ok(Value::Integer(2)));
        assert_eq!(world.property(h1, "wage"), Ok(Value::Integer(1)));
    }
}
