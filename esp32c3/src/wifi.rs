#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00..0x80 - Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for four interfaces."]
    #[inline(always)]
    pub const fn filter_bank(self, n: usize) -> FILTER_BANK {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <FILTER_BANK>::from_ptr(self.ptr.wrapping_add(0 + n * 64).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x80 - Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for four interfaces."]
    #[inline(always)]
    pub fn filter_bank_iter(self) -> crate::ArrayIter<FILTER_BANK> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 64, 2) }
    }
    #[doc = "0x84 - Controls the reception of frames"]
    #[inline(always)]
    pub const fn rx_ctrl(self) -> RX_CTRL {
        unsafe { <RX_CTRL>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88..0x94 - RX_DMA_LIST"]
    #[inline(always)]
    pub const fn rx_dma_list(self) -> RX_DMA_LIST {
        unsafe { <RX_DMA_LIST>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0xd8..0xe8 - Controls the RX filter for an interface"]
    #[inline(always)]
    pub const fn filter_control(self, n: usize) -> FILTER_CONTROL {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <FILTER_CONTROL>::from_ptr(self.ptr.wrapping_add(216 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd8..0xe8 - Controls the RX filter for an interface"]
    #[inline(always)]
    pub fn filter_control_iter(self) -> crate::ArrayIter<FILTER_CONTROL> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(216), 4, 4) }
    }
    #[doc = "0x100..0x110 - Configures which control frames pass the RX filter. Setting a bit lets that frame type pass the filter."]
    #[inline(always)]
    pub const fn rx_ctrl_filter(self, n: usize) -> RX_CTRL_FILTER {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <RX_CTRL_FILTER>::from_ptr(self.ptr.wrapping_add(256 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x110 - Configures which control frames pass the RX filter. Setting a bit lets that frame type pass the filter."]
    #[inline(always)]
    pub fn rx_ctrl_filter_iter(self) -> crate::ArrayIter<RX_CTRL_FILTER> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 4, 4) }
    }
    #[doc = "0x800..0x818 - Control registers for hardware crypto"]
    #[inline(always)]
    pub const fn crypto_control(self) -> CRYPTO_CONTROL {
        unsafe { <CRYPTO_CONTROL>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0xc3c..0xc44 - Status and clear for the WIFI_MAC interrupt"]
    #[inline(always)]
    pub const fn mac_interrupt(self) -> MAC_INTERRUPT {
        unsafe { <MAC_INTERRUPT>::from_ptr(self.ptr.wrapping_add(3132).cast()) }
    }
    #[doc = "0xca0 - Exact name and meaning unknown, used for initializing the MAC"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(3232).cast()) }
    }
    #[doc = "0xca4..0xcb4 - State of transmission queues"]
    #[inline(always)]
    pub const fn txq_state(self) -> TXQ_STATE {
        unsafe { <TXQ_STATE>::from_ptr(self.ptr.wrapping_add(3236).cast()) }
    }
    #[doc = "0xce4..0xd0c - Used to configure the TX slot."]
    #[inline(always)]
    pub const fn tx_slot_config(self, n: usize) -> TX_SLOT_CONFIG {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <TX_SLOT_CONFIG>::from_ptr(self.ptr.wrapping_add(3300 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xce4..0xd0c - Used to configure the TX slot."]
    #[inline(always)]
    pub fn tx_slot_config_iter(self) -> crate::ArrayIter<TX_SLOT_CONFIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(3300), 8, 5) }
    }
    #[doc = "0x11c8..0x11dc - PLCP1"]
    #[inline(always)]
    pub const fn plcp1(self, n: usize) -> PLCP1 {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <PLCP1>::from_ptr(self.ptr.wrapping_add(4552 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11c8..0x11dc - PLCP1"]
    #[inline(always)]
    pub fn plcp1_iter(self) -> crate::ArrayIter<PLCP1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4552), 76, 5) }
    }
    #[doc = "0x11cc..0x11e0 - Coexistence priorities of the TX slot, written by hal_set_tx_pti"]
    #[inline(always)]
    pub const fn tx_pti(self, n: usize) -> TX_PTI {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <TX_PTI>::from_ptr(self.ptr.wrapping_add(4556 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11cc..0x11e0 - Coexistence priorities of the TX slot, written by hal_set_tx_pti"]
    #[inline(always)]
    pub fn tx_pti_iter(self) -> crate::ArrayIter<TX_PTI> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4556), 76, 5) }
    }
    #[doc = "0x11d0..0x11e4 - HT-SIG field in HT preamble"]
    #[inline(always)]
    pub const fn ht_sig(self, n: usize) -> HT_SIG {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <HT_SIG>::from_ptr(self.ptr.wrapping_add(4560 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11d0..0x11e4 - HT-SIG field in HT preamble"]
    #[inline(always)]
    pub fn ht_sig_iter(self) -> crate::ArrayIter<HT_SIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4560), 76, 5) }
    }
    #[doc = "0x11e0..0x11f4 - exact meaning and name unknown, related to HT"]
    #[inline(always)]
    pub const fn ht_unknown(self, n: usize) -> HT_UNKNOWN {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <HT_UNKNOWN>::from_ptr(self.ptr.wrapping_add(4576 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11e0..0x11f4 - exact meaning and name unknown, related to HT"]
    #[inline(always)]
    pub fn ht_unknown_iter(self) -> crate::ArrayIter<HT_UNKNOWN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4576), 76, 5) }
    }
    #[doc = "0x11e4..0x11f8 - PLCP2"]
    #[inline(always)]
    pub const fn plcp2(self, n: usize) -> PLCP2 {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <PLCP2>::from_ptr(self.ptr.wrapping_add(4580 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11e4..0x11f8 - PLCP2"]
    #[inline(always)]
    pub fn plcp2_iter(self) -> crate::ArrayIter<PLCP2> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4580), 76, 5) }
    }
    #[doc = "0x11e8..0x11fc - duration of the frame exchange"]
    #[inline(always)]
    pub const fn duration(self, n: usize) -> DURATION {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <DURATION>::from_ptr(self.ptr.wrapping_add(4584 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11e8..0x11fc - duration of the frame exchange"]
    #[inline(always)]
    pub fn duration_iter(self) -> crate::ArrayIter<DURATION> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4584), 76, 5) }
    }
    #[doc = "0x11f0..0x1204 - TX result of the slot, read by hal_mac_get_txq_pmd"]
    #[inline(always)]
    pub const fn pmd(self, n: usize) -> PMD {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <PMD>::from_ptr(self.ptr.wrapping_add(4592 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11f0..0x1204 - TX result of the slot, read by hal_mac_get_txq_pmd"]
    #[inline(always)]
    pub fn pmd_iter(self) -> crate::ArrayIter<PMD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4592), 76, 5) }
    }
    #[doc = "0x1400..0x17e8 - Cryptographic keys for MPDU encapsulation and decapsulation"]
    #[inline(always)]
    pub const fn crypto_key_slot(self, n: usize) -> CRYPTO_KEY_SLOT {
        #[allow(clippy::no_effect)]
        [(); 25][n];
        unsafe { <CRYPTO_KEY_SLOT>::from_ptr(self.ptr.wrapping_add(5120 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1400..0x17e8 - Cryptographic keys for MPDU encapsulation and decapsulation"]
    #[inline(always)]
    pub fn crypto_key_slot_iter(self) -> crate::ArrayIter<CRYPTO_KEY_SLOT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(5120), 40, 25) }
    }
    #[doc = "0x2000 - Current value of the MAC timer"]
    #[inline(always)]
    pub const fn mac_time(self) -> MAC_TIME {
        unsafe { <MAC_TIME>::from_ptr(self.ptr.wrapping_add(8192).cast()) }
    }
    #[doc = "0x200c - Control for the per-interface TSF counters. Written by tsf_hal_get_counter_value, tsf_hal_set_counter_value and tsf_hal_set_tbtt_start_time."]
    #[inline(always)]
    pub const fn tsf_ctrl(self) -> TSF_CTRL {
        unsafe { <TSF_CTRL>::from_ptr(self.ptr.wrapping_add(8204).cast()) }
    }
    #[doc = "0x2010 - Low word of the value loaded into a TSF counter"]
    #[inline(always)]
    pub const fn tsf_load_low(self) -> TSF_LOAD_LOW {
        unsafe { <TSF_LOAD_LOW>::from_ptr(self.ptr.wrapping_add(8208).cast()) }
    }
    #[doc = "0x2014 - High word of the value loaded into a TSF counter"]
    #[inline(always)]
    pub const fn tsf_load_high(self) -> TSF_LOAD_HIGH {
        unsafe { <TSF_LOAD_HIGH>::from_ptr(self.ptr.wrapping_add(8212).cast()) }
    }
    #[doc = "0x2018 - Low word of the latched TSF counter"]
    #[inline(always)]
    pub const fn tsf_time_low(self) -> TSF_TIME_LOW {
        unsafe { <TSF_TIME_LOW>::from_ptr(self.ptr.wrapping_add(8216).cast()) }
    }
    #[doc = "0x201c - High word of the latched TSF counter"]
    #[inline(always)]
    pub const fn tsf_time_high(self) -> TSF_TIME_HIGH {
        unsafe { <TSF_TIME_HIGH>::from_ptr(self.ptr.wrapping_add(8220).cast()) }
    }
    #[doc = "0x2020 - TBTT start time, loaded into an interface with TSF_CTRL.LOAD_TBTT_START"]
    #[inline(always)]
    pub const fn tbtt_start(self) -> TBTT_START {
        unsafe { <TBTT_START>::from_ptr(self.ptr.wrapping_add(8224).cast()) }
    }
    #[doc = "0x2028..0x2038 - TSF and TBTT configuration of an interface"]
    #[inline(always)]
    pub const fn tsf_cfg(self, n: usize) -> TSF_CFG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TSF_CFG>::from_ptr(self.ptr.wrapping_add(8232 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2028..0x2038 - TSF and TBTT configuration of an interface"]
    #[inline(always)]
    pub fn tsf_cfg_iter(self) -> crate::ArrayIter<TSF_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8232), 12, 4) }
    }
    #[doc = "0x2030..0x2040 - TBTT interval and early time of an interface"]
    #[inline(always)]
    pub const fn tbtt_cfg(self, n: usize) -> TBTT_CFG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TBTT_CFG>::from_ptr(self.ptr.wrapping_add(8240 + n * 12).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2030..0x2040 - TBTT interval and early time of an interface"]
    #[inline(always)]
    pub fn tbtt_cfg_iter(self) -> crate::ArrayIter<TBTT_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8240), 12, 4) }
    }
    #[doc = "0x205c..0x206c - Configuration of a TSF timer"]
    #[inline(always)]
    pub const fn tsf_timer_cfg(self, n: usize) -> TSF_TIMER_CFG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TSF_TIMER_CFG>::from_ptr(self.ptr.wrapping_add(8284 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x205c..0x206c - Configuration of a TSF timer"]
    #[inline(always)]
    pub fn tsf_timer_cfg_iter(self) -> crate::ArrayIter<TSF_TIMER_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8284), 8, 4) }
    }
    #[doc = "0x2060..0x2070 - Target of a TSF timer, written by tsf_hal_set_timer_target"]
    #[inline(always)]
    pub const fn tsf_timer_target(self, n: usize) -> TSF_TIMER_TARGET {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TSF_TIMER_TARGET>::from_ptr(self.ptr.wrapping_add(8288 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2060..0x2070 - Target of a TSF timer, written by tsf_hal_set_timer_target"]
    #[inline(always)]
    pub fn tsf_timer_target_iter(self) -> crate::ArrayIter<TSF_TIMER_TARGET> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8288), 8, 4) }
    }
    #[doc = "0x2110 - Interrupt enable for the WIFI_PWR interrupt. TBTT of interface n is bit (4 - n), TSF timer n is bit (8 - n)."]
    #[inline(always)]
    pub const fn pwr_int_enable(self) -> PWR_INT_ENABLE {
        unsafe { <PWR_INT_ENABLE>::from_ptr(self.ptr.wrapping_add(8464).cast()) }
    }
    #[doc = "0x2118..0x2120 - Status and clear for the WIFI_PWR interrupt"]
    #[inline(always)]
    pub const fn pwr_interrupt(self) -> PWR_INTERRUPT {
        unsafe { <PWR_INTERRUPT>::from_ptr(self.ptr.wrapping_add(8472).cast()) }
    }
}
#[doc = "Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for four interfaces."]
pub use self::filter_bank::FILTER_BANK;
#[doc = r"Cluster"]
#[doc = "Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for four interfaces."]
pub mod filter_bank;
#[doc = "Controls the reception of frames\n\nRead-write, reset value `0`. Fields: [`R`](rx_ctrl::R), [`W`](rx_ctrl::W)."]
pub type RX_CTRL = crate::Reg<rx_ctrl::RX_CTRL_SPEC>;
#[doc = "Controls the reception of frames"]
pub mod rx_ctrl;
#[doc = "RX_DMA_LIST"]
pub use self::rx_dma_list::RX_DMA_LIST;
#[doc = r"Cluster"]
#[doc = "RX_DMA_LIST"]
pub mod rx_dma_list;
#[doc = "Controls the RX filter for an interface\n\nRead-write, reset value `0`. Fields: [`R`](filter_control::R), [`W`](filter_control::W)."]
pub type FILTER_CONTROL = crate::Reg<filter_control::FILTER_CONTROL_SPEC>;
#[doc = "Controls the RX filter for an interface"]
pub mod filter_control;
#[doc = "Configures which control frames pass the RX filter. Setting a bit lets that frame type pass the filter.\n\nRead-write, reset value `0`. Fields: [`R`](rx_ctrl_filter::R), [`W`](rx_ctrl_filter::W)."]
pub type RX_CTRL_FILTER = crate::Reg<rx_ctrl_filter::RX_CTRL_FILTER_SPEC>;
#[doc = "Configures which control frames pass the RX filter. Setting a bit lets that frame type pass the filter."]
pub mod rx_ctrl_filter;
#[doc = "Control registers for hardware crypto"]
pub use self::crypto_control::CRYPTO_CONTROL;
#[doc = r"Cluster"]
#[doc = "Control registers for hardware crypto"]
pub mod crypto_control;
#[doc = "Status and clear for the WIFI_MAC interrupt"]
pub use self::mac_interrupt::MAC_INTERRUPT;
#[doc = r"Cluster"]
#[doc = "Status and clear for the WIFI_MAC interrupt"]
pub mod mac_interrupt;
#[doc = "Exact name and meaning unknown, used for initializing the MAC\n\nRead-write, reset value `0`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "Exact name and meaning unknown, used for initializing the MAC"]
pub mod ctrl;
#[doc = "State of transmission queues"]
pub use self::txq_state::TXQ_STATE;
#[doc = r"Cluster"]
#[doc = "State of transmission queues"]
pub mod txq_state;
#[doc = "Used to configure the TX slot."]
pub use self::tx_slot_config::TX_SLOT_CONFIG;
#[doc = r"Cluster"]
#[doc = "Used to configure the TX slot."]
pub mod tx_slot_config;
#[doc = "PLCP1\n\nRead-write, reset value `0`. Fields: [`R`](plcp1::R), [`W`](plcp1::W)."]
pub type PLCP1 = crate::Reg<plcp1::PLCP1_SPEC>;
#[doc = "PLCP1"]
pub mod plcp1;
#[doc = "HT-SIG field in HT preamble\n\nRead-write, reset value `0`. Fields: [`R`](ht_sig::R), [`W`](ht_sig::W)."]
pub type HT_SIG = crate::Reg<ht_sig::HT_SIG_SPEC>;
#[doc = "HT-SIG field in HT preamble"]
pub mod ht_sig;
#[doc = "exact meaning and name unknown, related to HT\n\nRead-write, reset value `0`. Fields: [`R`](ht_unknown::R), [`W`](ht_unknown::W)."]
pub type HT_UNKNOWN = crate::Reg<ht_unknown::HT_UNKNOWN_SPEC>;
#[doc = "exact meaning and name unknown, related to HT"]
pub mod ht_unknown;
#[doc = "PLCP2\n\nRead-write, reset value `0`. Fields: [`R`](plcp2::R), [`W`](plcp2::W)."]
pub type PLCP2 = crate::Reg<plcp2::PLCP2_SPEC>;
#[doc = "PLCP2"]
pub mod plcp2;
#[doc = "duration of the frame exchange\n\nRead-write, reset value `0`. Fields: [`R`](duration::R), [`W`](duration::W)."]
pub type DURATION = crate::Reg<duration::DURATION_SPEC>;
#[doc = "duration of the frame exchange"]
pub mod duration;
#[doc = "TX result of the slot, read by hal_mac_get_txq_pmd\n\nRead-write, reset value `0`. Fields: [`R`](pmd::R), [`W`](pmd::W)."]
pub type PMD = crate::Reg<pmd::PMD_SPEC>;
#[doc = "TX result of the slot, read by hal_mac_get_txq_pmd"]
pub mod pmd;
#[doc = "Cryptographic keys for MPDU encapsulation and decapsulation"]
pub use self::crypto_key_slot::CRYPTO_KEY_SLOT;
#[doc = r"Cluster"]
#[doc = "Cryptographic keys for MPDU encapsulation and decapsulation"]
pub mod crypto_key_slot;
#[doc = "Coexistence priorities of the TX slot, written by hal_set_tx_pti\n\nRead-write, reset value `0`. Fields: [`R`](tx_pti::R), [`W`](tx_pti::W)."]
pub type TX_PTI = crate::Reg<tx_pti::TX_PTI_SPEC>;
#[doc = "Coexistence priorities of the TX slot, written by hal_set_tx_pti"]
pub mod tx_pti;
#[doc = "Current value of the MAC timer\n\nRead-write, reset value `0`. Fields: [`R`](mac_time::R), [`W`](mac_time::W)."]
pub type MAC_TIME = crate::Reg<mac_time::MAC_TIME_SPEC>;
#[doc = "Current value of the MAC timer"]
pub mod mac_time;
#[doc = "Control for the per-interface TSF counters. Written by tsf_hal_get_counter_value, tsf_hal_set_counter_value and tsf_hal_set_tbtt_start_time.\n\nRead-write, reset value `0`. Fields: [`R`](tsf_ctrl::R), [`W`](tsf_ctrl::W)."]
pub type TSF_CTRL = crate::Reg<tsf_ctrl::TSF_CTRL_SPEC>;
#[doc = "Control for the per-interface TSF counters. Written by tsf_hal_get_counter_value, tsf_hal_set_counter_value and tsf_hal_set_tbtt_start_time."]
pub mod tsf_ctrl;
#[doc = "Low word of the value loaded into a TSF counter\n\nRead-write, reset value `0`. Fields: [`R`](tsf_load_low::R), [`W`](tsf_load_low::W)."]
pub type TSF_LOAD_LOW = crate::Reg<tsf_load_low::TSF_LOAD_LOW_SPEC>;
#[doc = "Low word of the value loaded into a TSF counter"]
pub mod tsf_load_low;
#[doc = "High word of the value loaded into a TSF counter\n\nRead-write, reset value `0`. Fields: [`R`](tsf_load_high::R), [`W`](tsf_load_high::W)."]
pub type TSF_LOAD_HIGH = crate::Reg<tsf_load_high::TSF_LOAD_HIGH_SPEC>;
#[doc = "High word of the value loaded into a TSF counter"]
pub mod tsf_load_high;
#[doc = "Low word of the latched TSF counter\n\nRead-write, reset value `0`. Fields: [`R`](tsf_time_low::R), [`W`](tsf_time_low::W)."]
pub type TSF_TIME_LOW = crate::Reg<tsf_time_low::TSF_TIME_LOW_SPEC>;
#[doc = "Low word of the latched TSF counter"]
pub mod tsf_time_low;
#[doc = "High word of the latched TSF counter\n\nRead-write, reset value `0`. Fields: [`R`](tsf_time_high::R), [`W`](tsf_time_high::W)."]
pub type TSF_TIME_HIGH = crate::Reg<tsf_time_high::TSF_TIME_HIGH_SPEC>;
#[doc = "High word of the latched TSF counter"]
pub mod tsf_time_high;
#[doc = "TBTT start time, loaded into an interface with TSF_CTRL.LOAD_TBTT_START\n\nRead-write, reset value `0`. Fields: [`R`](tbtt_start::R), [`W`](tbtt_start::W)."]
pub type TBTT_START = crate::Reg<tbtt_start::TBTT_START_SPEC>;
#[doc = "TBTT start time, loaded into an interface with TSF_CTRL.LOAD_TBTT_START"]
pub mod tbtt_start;
#[doc = "TSF and TBTT configuration of an interface\n\nRead-write, reset value `0`. Fields: [`R`](tsf_cfg::R), [`W`](tsf_cfg::W)."]
pub type TSF_CFG = crate::Reg<tsf_cfg::TSF_CFG_SPEC>;
#[doc = "TSF and TBTT configuration of an interface"]
pub mod tsf_cfg;
#[doc = "TBTT interval and early time of an interface\n\nRead-write, reset value `0`. Fields: [`R`](tbtt_cfg::R), [`W`](tbtt_cfg::W)."]
pub type TBTT_CFG = crate::Reg<tbtt_cfg::TBTT_CFG_SPEC>;
#[doc = "TBTT interval and early time of an interface"]
pub mod tbtt_cfg;
#[doc = "Configuration of a TSF timer\n\nRead-write, reset value `0`. Fields: [`R`](tsf_timer_cfg::R), [`W`](tsf_timer_cfg::W)."]
pub type TSF_TIMER_CFG = crate::Reg<tsf_timer_cfg::TSF_TIMER_CFG_SPEC>;
#[doc = "Configuration of a TSF timer"]
pub mod tsf_timer_cfg;
#[doc = "Target of a TSF timer, written by tsf_hal_set_timer_target\n\nRead-write, reset value `0`. Fields: [`R`](tsf_timer_target::R), [`W`](tsf_timer_target::W)."]
pub type TSF_TIMER_TARGET = crate::Reg<tsf_timer_target::TSF_TIMER_TARGET_SPEC>;
#[doc = "Target of a TSF timer, written by tsf_hal_set_timer_target"]
pub mod tsf_timer_target;
#[doc = "Interrupt enable for the WIFI_PWR interrupt. TBTT of interface n is bit (4 - n), TSF timer n is bit (8 - n).\n\nRead-write, reset value `0`. Fields: [`R`](pwr_int_enable::R), [`W`](pwr_int_enable::W)."]
pub type PWR_INT_ENABLE = crate::Reg<pwr_int_enable::PWR_INT_ENABLE_SPEC>;
#[doc = "Interrupt enable for the WIFI_PWR interrupt. TBTT of interface n is bit (4 - n), TSF timer n is bit (8 - n)."]
pub mod pwr_int_enable;
#[doc = "Status and clear for the WIFI_PWR interrupt"]
pub use self::pwr_interrupt::PWR_INTERRUPT;
#[doc = r"Cluster"]
#[doc = "Status and clear for the WIFI_PWR interrupt"]
pub mod pwr_interrupt;
