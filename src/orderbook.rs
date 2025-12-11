use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use crate::interfaces::{OrderBook, Price, Quantity, Side, Update};

pub struct OrderBookImpl {
    bids: HashMap<Price, Quantity>,
    asks: HashMap<Price, Quantity>,
    bid_heap: BinaryHeap<Price>,
    ask_heap: BinaryHeap<Reverse<Price>>,
    best_bid: Option<Price>,
    best_ask: Option<Price>,
}

impl OrderBook for OrderBookImpl {
    fn new() -> Self {
        Self {
            bids: HashMap::with_capacity(2048),
            asks: HashMap::with_capacity(2048),
            bid_heap: BinaryHeap::with_capacity(2048),
            ask_heap: BinaryHeap::with_capacity(2048),
            best_bid: None,
            best_ask: None,
        }
    }

    fn apply_update(&mut self, update: Update) {
        match update {
            Update::Set {
                price,
                quantity,
                side,
            } => match side {
                Side::Bid => self.set_bid(price, quantity),
                Side::Ask => self.set_ask(price, quantity),
            },
            Update::Remove { price, side } => match side {
                Side::Bid => self.remove_bid(price),
                Side::Ask => self.remove_ask(price),
            },
        }
    }

    fn get_spread(&self) -> Option<Price> {
        match (self.best_bid, self.best_ask) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        }
    }

    fn get_best_bid(&self) -> Option<Price> {
        self.best_bid
    }

    fn get_best_ask(&self) -> Option<Price> {
        self.best_ask
    }

    fn get_quantity_at(&self, price: Price, side: Side) -> Option<Quantity> {
        match side {
            Side::Bid => self.bids.get(&price),
            Side::Ask => self.asks.get(&price),
        }
        .copied()
    }

    fn get_top_levels(&self, side: Side, n: usize) -> Vec<(Price, Quantity)> {
        let mut levels: Vec<(Price, Quantity)> = match side {
            Side::Bid => self.bids.iter().map(|(&p, &q)| (p, q)).collect(),
            Side::Ask => self.asks.iter().map(|(&p, &q)| (p, q)).collect(),
        };

        levels.sort_unstable_by(|(p1, _), (p2, _)| match side {
            Side::Bid => p2.cmp(p1),
            Side::Ask => p1.cmp(p2),
        });

        levels.truncate(n);
        levels
    }

    fn get_total_quantity(&self, side: Side) -> Quantity {
        let iter = match side {
            Side::Bid => self.bids.values(),
            Side::Ask => self.asks.values(),
        };
        iter.copied().sum()
    }
}

impl OrderBookImpl {
    #[inline]
    fn set_bid(&mut self, price: Price, quantity: Quantity) {
        if quantity == 0 {
            self.remove_bid(price);
            return;
        }

        let was_present = self.bids.insert(price, quantity).is_some();
        if !was_present {
            self.bid_heap.push(price);
        }

        if self.best_bid.map_or(true, |b| price > b) {
            self.best_bid = Some(price);
        }
    }

    #[inline]
    fn set_ask(&mut self, price: Price, quantity: Quantity) {
        if quantity == 0 {
            self.remove_ask(price);
            return;
        }

        let was_present = self.asks.insert(price, quantity).is_some();
        if !was_present {
            self.ask_heap.push(Reverse(price));
        }

        if self.best_ask.map_or(true, |a| price < a) {
            self.best_ask = Some(price);
        }
    }

    #[inline]
    fn remove_bid(&mut self, price: Price) {
        if self.bids.remove(&price).is_some() && self.best_bid == Some(price) {
            self.refresh_best_bid();
        }
    }

    #[inline]
    fn remove_ask(&mut self, price: Price) {
        if self.asks.remove(&price).is_some() && self.best_ask == Some(price) {
            self.refresh_best_ask();
        }
    }

    #[inline]
    fn refresh_best_bid(&mut self) {
        while let Some(&price) = self.bid_heap.peek() {
            if self.bids.get(&price).map_or(false, |&qty| qty > 0) {
                self.best_bid = Some(price);
                return;
            }
            self.bid_heap.pop();
        }
        self.best_bid = None;
    }

    #[inline]
    fn refresh_best_ask(&mut self) {
        while let Some(&Reverse(price)) = self.ask_heap.peek() {
            if self.asks.get(&price).map_or(false, |&qty| qty > 0) {
                self.best_ask = Some(price);
                return;
            }
            self.ask_heap.pop();
        }
        self.best_ask = None;
    }
}
