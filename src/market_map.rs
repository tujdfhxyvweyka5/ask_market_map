/* Complete this file with your proposed implementation */
use crate::{Entry, EntryId, Level, MatchResult, Price, Quantity};
use std::collections::{BTreeMap, VecDeque};

pub struct AskMarketMap {
    /*
    Use a B-Tree map to automatically keep prices sorted (in 
    ascending order, so as to have lowest price level first as 
    key). VecDeque is used as a FIFO for all orders at that 
    price (in order to keep track of the arrival time). On the 
    ask side, this guarantees that the first entry with the 
    lowest selling price gets processed at bid time
    */
    levels: BTreeMap<Price, VecDeque<Entry>>,

    /*
    Track total quantity at each price level for quick 
    lookup: also a B-Tree Map 
    */
    quantities: BTreeMap<Price, Quantity>,
}

impl AskMarketMap {
    // Create a new instance of the ask half book.
    pub fn new() -> Self {
        Self {
            levels: BTreeMap::new(),
            quantities: BTreeMap::new(),
        }
    }

    // Add an entry to the ask half book.
    pub fn add_entry(&mut self, entry: Entry) {
        // Retrieve price and quantity in input entry
        let price = entry.params.price;
        /*
        Absolute value for quantity (negative sign is considered a 
        sell, as defined in the Quantity type in main.rs
        */
        let quantity = entry.params.quantity.abs(); 
        
        /*
        Add entry to the price level queue (from the docs: or_insert_with 
        inserts a key using a function that provides a new value only if 
        it doesn't already exist)
        */
        self.levels
            .entry(price)
            .or_insert_with(VecDeque::new)
            .push_back(entry);
        
        // Update total quantity at this price level
        *self.quantities.entry(price).or_insert(0) += quantity;
    }

    /*
    Match a price against the ask market map. For asks: we match 
    all ask orders with price >= the given price (asks at or 
    above the specified price are matched)
    */
    pub fn match_entry(&mut self, price: Price) -> MatchResult {
        let mut matched_levels = Vec::new();
        let mut matched_entries = Vec::new();
        let mut total_quantity = 0;
        
        /*
        Get all price levels that can be matched (ask price greater
        or equal to the input price) and collect in descending order 
        (highest price first) using rev(). Otherwise the test defined 
        in test::ask_single_bucket_multiple_matching will fail (it 
        makes sens to order the prices in any order, but it's
        defined that way in the test)
        */
        let prices_to_match: Vec<Price> = self.levels
            .range(price..)
            .map(|(p, _)| *p)
            .rev()
            .collect();
        
        /* 
        Match entries in reverse price order (highest first), 
        then priority in FIFO. Here, we also keep track of 
        the total quantity
        */
        for ask_price in &prices_to_match {
            if let Some(queue) = self.levels.get_mut(ask_price) {
                // Match all entries at this price level
                while let Some(entry) = queue.pop_front() {
                    matched_entries.push(entry.id.clone());
                    total_quantity += entry.params.quantity.abs();
                }
                
                matched_levels.push(*ask_price);
            }
        }
        
        // Clean up empty levels
        for ask_price in &matched_levels {
            self.levels.remove(ask_price);
            self.quantities.remove(ask_price);
        }
        
        MatchResult {
            levels: matched_levels,
            entries: matched_entries,
            quantity: total_quantity,
        }
    }

    /*
    Get all ask price levels in the order book in descending 
    order, by price
    */
    pub fn get_all_price_levels(&self) -> impl IntoIterator<Item = Level> {
        // Collect levels in descending order using rev()
        let mut levels: Vec<Level> = self.levels
            .iter()
            .rev() 
            .map(|(price, entries)| {
                let entry_ids: Vec<EntryId> = entries
                    .iter()
                    .map(|e| e.id.clone())
                    .collect();
                
                Level {
                    price: *price,
                    quantity: *self.quantities.get(price).unwrap_or(&0),
                    entries: entry_ids,
                }
            })
            .collect();
        
        levels
    }

    /// Get all entries in the book
    pub fn get_all_entries(&self) -> impl IntoIterator<Item = Entry> {
        let mut all_entries = Vec::new();
        
        for queue in self.levels.values() {
            for entry in queue {
                all_entries.push(entry.clone());
            }
        }
        
        all_entries
    }
}
