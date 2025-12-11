pub type Price = i64;

pub type Quantity = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone)]
pub enum Update {
    Set {
        price: Price,
        quantity: Quantity,
        side: Side,
    },

    Remove { price: Price, side: Side },
}

pub trait OrderBook: Send + Sync {
    fn new() -> Self
    where
        Self: Sized;

    fn apply_update(&mut self, update: Update);

    fn get_spread(&self) -> Option<Price>;

    fn get_best_bid(&self) -> Option<Price>;

    fn get_best_ask(&self) -> Option<Price>;

    fn get_quantity_at(&self, price: Price, side: Side) -> Option<Quantity>;

    fn get_top_levels(&self, side: Side, n: usize) -> Vec<(Price, Quantity)>;

    fn get_total_quantity(&self, side: Side) -> Quantity;
}
