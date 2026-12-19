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
    #[doc = "0x2e8 - "]
    #[inline(always)]
    pub const fn hw_stat_ack_int(self) -> HW_STAT_ACK_INT {
        unsafe { <HW_STAT_ACK_INT>::from_ptr(self.ptr.wrapping_add(744).cast()) }
    }
    #[doc = "0x2ec - "]
    #[inline(always)]
    pub const fn hw_stat_rts_int(self) -> HW_STAT_RTS_INT {
        unsafe { <HW_STAT_RTS_INT>::from_ptr(self.ptr.wrapping_add(748).cast()) }
    }
    #[doc = "0x2f0 - "]
    #[inline(always)]
    pub const fn hw_stat_cts_int(self) -> HW_STAT_CTS_INT {
        unsafe { <HW_STAT_CTS_INT>::from_ptr(self.ptr.wrapping_add(752).cast()) }
    }
    #[doc = "0x2f4 - "]
    #[inline(always)]
    pub const fn hw_stat_rifs_int(self) -> HW_STAT_RIFS_INT {
        unsafe { <HW_STAT_RIFS_INT>::from_ptr(self.ptr.wrapping_add(756).cast()) }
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
    #[doc = "0xca0 - MAC state control"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(3232).cast()) }
    }
    #[doc = "0xca4..0xcb4 - State of transmission queues"]
    #[inline(always)]
    pub const fn txq_state(self) -> TXQ_STATE {
        unsafe { <TXQ_STATE>::from_ptr(self.ptr.wrapping_add(3236).cast()) }
    }
    #[doc = "0xce4..0xd0c - Configuration and DMA descriptor of a TX slot"]
    #[inline(always)]
    pub const fn tx_slot_config(self, n: usize) -> TX_SLOT_CONFIG {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <TX_SLOT_CONFIG>::from_ptr(self.ptr.wrapping_add(3300 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xce4..0xd0c - Configuration and DMA descriptor of a TX slot"]
    #[inline(always)]
    pub fn tx_slot_config_iter(self) -> crate::ArrayIter<TX_SLOT_CONFIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(3300), 8, 5) }
    }
    #[doc = "0x11c8..0x11dc - PHY rate, length, key slot and HT flag of a TX slot"]
    #[inline(always)]
    pub const fn plcp1(self, n: usize) -> PLCP1 {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <PLCP1>::from_ptr(self.ptr.wrapping_add(4552 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11c8..0x11dc - PHY rate, length, key slot and HT flag of a TX slot"]
    #[inline(always)]
    pub fn plcp1_iter(self) -> crate::ArrayIter<PLCP1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4552), 76, 5) }
    }
    #[doc = "0x11d0..0x11e4 - HT-SIG word of the HT preamble for a TX slot"]
    #[inline(always)]
    pub const fn ht_sig(self, n: usize) -> HT_SIG {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <HT_SIG>::from_ptr(self.ptr.wrapping_add(4560 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11d0..0x11e4 - HT-SIG word of the HT preamble for a TX slot"]
    #[inline(always)]
    pub fn ht_sig_iter(self) -> crate::ArrayIter<HT_SIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4560), 76, 5) }
    }
    #[doc = "0x11e0..0x11f4 - Length and rate word of a TX slot"]
    #[inline(always)]
    pub const fn ht_unknown(self, n: usize) -> HT_UNKNOWN {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <HT_UNKNOWN>::from_ptr(self.ptr.wrapping_add(4576 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11e0..0x11f4 - Length and rate word of a TX slot"]
    #[inline(always)]
    pub fn ht_unknown_iter(self) -> crate::ArrayIter<HT_UNKNOWN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4576), 76, 5) }
    }
    #[doc = "0x11e4..0x11f8 - Per-slot PLCP2 word"]
    #[inline(always)]
    pub const fn plcp2(self, n: usize) -> PLCP2 {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <PLCP2>::from_ptr(self.ptr.wrapping_add(4580 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11e4..0x11f8 - Per-slot PLCP2 word"]
    #[inline(always)]
    pub fn plcp2_iter(self) -> crate::ArrayIter<PLCP2> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4580), 76, 5) }
    }
    #[doc = "0x11e8..0x11fc - Duration of the frame exchange"]
    #[inline(always)]
    pub const fn duration(self, n: usize) -> DURATION {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <DURATION>::from_ptr(self.ptr.wrapping_add(4584 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11e8..0x11fc - Duration of the frame exchange"]
    #[inline(always)]
    pub fn duration_iter(self) -> crate::ArrayIter<DURATION> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4584), 76, 5) }
    }
    #[doc = "0x11f0..0x1204 - MAC protocol result of a TX slot"]
    #[inline(always)]
    pub const fn pmd(self, n: usize) -> PMD {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <PMD>::from_ptr(self.ptr.wrapping_add(4592 + n * 76).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11f0..0x1204 - MAC protocol result of a TX slot"]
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
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_ack_int::R), [`W`](hw_stat_ack_int::W)."]
pub type HW_STAT_ACK_INT = crate::Reg<hw_stat_ack_int::HW_STAT_ACK_INT_SPEC>;
#[doc = ""]
pub mod hw_stat_ack_int;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_rts_int::R), [`W`](hw_stat_rts_int::W)."]
pub type HW_STAT_RTS_INT = crate::Reg<hw_stat_rts_int::HW_STAT_RTS_INT_SPEC>;
#[doc = ""]
pub mod hw_stat_rts_int;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_cts_int::R), [`W`](hw_stat_cts_int::W)."]
pub type HW_STAT_CTS_INT = crate::Reg<hw_stat_cts_int::HW_STAT_CTS_INT_SPEC>;
#[doc = ""]
pub mod hw_stat_cts_int;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_rifs_int::R), [`W`](hw_stat_rifs_int::W)."]
pub type HW_STAT_RIFS_INT = crate::Reg<hw_stat_rifs_int::HW_STAT_RIFS_INT_SPEC>;
#[doc = ""]
pub mod hw_stat_rifs_int;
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
#[doc = "Current value of the MAC timer\n\nRead-write, reset value `0`. Fields: [`R`](mac_time::R), [`W`](mac_time::W)."]
pub type MAC_TIME = crate::Reg<mac_time::MAC_TIME_SPEC>;
#[doc = "Current value of the MAC timer"]
pub mod mac_time;
#[doc = "Status and clear for the WIFI_PWR interrupt"]
pub use self::pwr_interrupt::PWR_INTERRUPT;
#[doc = r"Cluster"]
#[doc = "Status and clear for the WIFI_PWR interrupt"]
pub mod pwr_interrupt;
#[doc = "MAC state control\n\nRead-write, reset value `0`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "MAC state control"]
pub mod ctrl;
#[doc = "State of transmission queues"]
pub use self::txq_state::TXQ_STATE;
#[doc = r"Cluster"]
#[doc = "State of transmission queues"]
pub mod txq_state;
#[doc = "Configuration and DMA descriptor of a TX slot"]
pub use self::tx_slot_config::TX_SLOT_CONFIG;
#[doc = r"Cluster"]
#[doc = "Configuration and DMA descriptor of a TX slot"]
pub mod tx_slot_config;
#[doc = "PHY rate, length, key slot and HT flag of a TX slot\n\nRead-write, reset value `0`. Fields: [`R`](plcp1::R), [`W`](plcp1::W)."]
pub type PLCP1 = crate::Reg<plcp1::PLCP1_SPEC>;
#[doc = "PHY rate, length, key slot and HT flag of a TX slot"]
pub mod plcp1;
#[doc = "HT-SIG word of the HT preamble for a TX slot\n\nRead-write, reset value `0`. Fields: [`R`](ht_sig::R), [`W`](ht_sig::W)."]
pub type HT_SIG = crate::Reg<ht_sig::HT_SIG_SPEC>;
#[doc = "HT-SIG word of the HT preamble for a TX slot"]
pub mod ht_sig;
#[doc = "Length and rate word of a TX slot\n\nRead-write, reset value `0`. Fields: [`R`](ht_unknown::R), [`W`](ht_unknown::W)."]
pub type HT_UNKNOWN = crate::Reg<ht_unknown::HT_UNKNOWN_SPEC>;
#[doc = "Length and rate word of a TX slot"]
pub mod ht_unknown;
#[doc = "Per-slot PLCP2 word\n\nRead-write, reset value `0`. Fields: [`R`](plcp2::R), [`W`](plcp2::W)."]
pub type PLCP2 = crate::Reg<plcp2::PLCP2_SPEC>;
#[doc = "Per-slot PLCP2 word"]
pub mod plcp2;
#[doc = "Duration of the frame exchange\n\nRead-write, reset value `0`. Fields: [`R`](duration::R), [`W`](duration::W)."]
pub type DURATION = crate::Reg<duration::DURATION_SPEC>;
#[doc = "Duration of the frame exchange"]
pub mod duration;
#[doc = "MAC protocol result of a TX slot\n\nRead-only, reset value `0`. Fields: [`R`](pmd::R)."]
pub type PMD = crate::Reg<pmd::PMD_SPEC>;
#[doc = "MAC protocol result of a TX slot"]
pub mod pmd;
#[doc = "Cryptographic keys for MPDU encapsulation and decapsulation"]
pub use self::crypto_key_slot::CRYPTO_KEY_SLOT;
#[doc = r"Cluster"]
#[doc = "Cryptographic keys for MPDU encapsulation and decapsulation"]
pub mod crypto_key_slot;
