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
    #[doc = "0x00..0x80 - Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for two interfaces."]
    #[inline(always)]
    pub const fn filter_bank(self, n: usize) -> FILTER_BANK {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <FILTER_BANK>::from_ptr(self.ptr.wrapping_add(0 + n * 64).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x80 - Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for two interfaces."]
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
    #[doc = "0xf8..0x108 - Configures which control frames pass the RX filter. Setting a bit lets that frame type pass the filter."]
    #[inline(always)]
    pub const fn rx_ctrl_filter(self, n: usize) -> RX_CTRL_FILTER {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <RX_CTRL_FILTER>::from_ptr(self.ptr.wrapping_add(248 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xf8..0x108 - Configures which control frames pass the RX filter. Setting a bit lets that frame type pass the filter."]
    #[inline(always)]
    pub fn rx_ctrl_filter_iter(self) -> crate::ArrayIter<RX_CTRL_FILTER> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(248), 4, 4) }
    }
    #[doc = "0x2bc - "]
    #[inline(always)]
    pub const fn hw_stat_ack_int(self) -> HW_STAT_ACK_INT {
        unsafe { <HW_STAT_ACK_INT>::from_ptr(self.ptr.wrapping_add(700).cast()) }
    }
    #[doc = "0x2c0 - "]
    #[inline(always)]
    pub const fn hw_stat_rts_int(self) -> HW_STAT_RTS_INT {
        unsafe { <HW_STAT_RTS_INT>::from_ptr(self.ptr.wrapping_add(704).cast()) }
    }
    #[doc = "0x2c4 - "]
    #[inline(always)]
    pub const fn hw_stat_cts_int(self) -> HW_STAT_CTS_INT {
        unsafe { <HW_STAT_CTS_INT>::from_ptr(self.ptr.wrapping_add(708).cast()) }
    }
    #[doc = "0x2c8 - "]
    #[inline(always)]
    pub const fn hw_stat_rifs_int(self) -> HW_STAT_RIFS_INT {
        unsafe { <HW_STAT_RIFS_INT>::from_ptr(self.ptr.wrapping_add(712).cast()) }
    }
    #[doc = "0x2cc - "]
    #[inline(always)]
    pub const fn hw_stat_rx_success(self) -> HW_STAT_RX_SUCCESS {
        unsafe { <HW_STAT_RX_SUCCESS>::from_ptr(self.ptr.wrapping_add(716).cast()) }
    }
    #[doc = "0x2d0 - "]
    #[inline(always)]
    pub const fn hw_stat_rx_end(self) -> HW_STAT_RX_END {
        unsafe { <HW_STAT_RX_END>::from_ptr(self.ptr.wrapping_add(720).cast()) }
    }
    #[doc = "0x2d8 - "]
    #[inline(always)]
    pub const fn hw_stat_hop_err(self) -> HW_STAT_HOP_ERR {
        unsafe { <HW_STAT_HOP_ERR>::from_ptr(self.ptr.wrapping_add(728).cast()) }
    }
    #[doc = "0x2dc - "]
    #[inline(always)]
    pub const fn hw_stat_full2(self) -> HW_STAT_FULL2 {
        unsafe { <HW_STAT_FULL2>::from_ptr(self.ptr.wrapping_add(732).cast()) }
    }
    #[doc = "0x2e0 - "]
    #[inline(always)]
    pub const fn hw_stat_block_err(self) -> HW_STAT_BLOCK_ERR {
        unsafe { <HW_STAT_BLOCK_ERR>::from_ptr(self.ptr.wrapping_add(736).cast()) }
    }
    #[doc = "0x800..0x818 - Control registers for hardware crypto"]
    #[inline(always)]
    pub const fn crypto_control(self) -> CRYPTO_CONTROL {
        unsafe { <CRYPTO_CONTROL>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0xc00 - Current value of the MAC timer"]
    #[inline(always)]
    pub const fn mac_time(self) -> MAC_TIME {
        unsafe { <MAC_TIME>::from_ptr(self.ptr.wrapping_add(3072).cast()) }
    }
    #[doc = "0xc48..0xc50 - Status and clear for the Wi-Fi MAC interrupt"]
    #[inline(always)]
    pub const fn mac_interrupt(self) -> MAC_INTERRUPT {
        unsafe { <MAC_INTERRUPT>::from_ptr(self.ptr.wrapping_add(3144).cast()) }
    }
    #[doc = "0xcb8 - Exact name and meaning unknown, used for initializing the MAC"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(3256).cast()) }
    }
    #[doc = "0xcbc..0xccc - State of transmission queues"]
    #[inline(always)]
    pub const fn txq_state(self) -> TXQ_STATE {
        unsafe { <TXQ_STATE>::from_ptr(self.ptr.wrapping_add(3260).cast()) }
    }
    #[doc = "0xcfc..0xd24 - Used to configure the TX slot."]
    #[inline(always)]
    pub const fn tx_slot_config(self, n: usize) -> TX_SLOT_CONFIG {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <TX_SLOT_CONFIG>::from_ptr(self.ptr.wrapping_add(3324 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xcfc..0xd24 - Used to configure the TX slot."]
    #[inline(always)]
    pub fn tx_slot_config_iter(self) -> crate::ArrayIter<TX_SLOT_CONFIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(3324), 8, 5) }
    }
    #[doc = "0xd58 - "]
    #[inline(always)]
    pub const fn hw_stat_tx_rts(self) -> HW_STAT_TX_RTS {
        unsafe { <HW_STAT_TX_RTS>::from_ptr(self.ptr.wrapping_add(3416).cast()) }
    }
    #[doc = "0xd5c - "]
    #[inline(always)]
    pub const fn hw_stat_tx_cts(self) -> HW_STAT_TX_CTS {
        unsafe { <HW_STAT_TX_CTS>::from_ptr(self.ptr.wrapping_add(3420).cast()) }
    }
    #[doc = "0xd60 - "]
    #[inline(always)]
    pub const fn hw_stat_tx_ack(self) -> HW_STAT_TX_ACK {
        unsafe { <HW_STAT_TX_ACK>::from_ptr(self.ptr.wrapping_add(3424).cast()) }
    }
    #[doc = "0xd64 - "]
    #[inline(always)]
    pub const fn hw_stat_trcts(self) -> HW_STAT_TRCTS {
        unsafe { <HW_STAT_TRCTS>::from_ptr(self.ptr.wrapping_add(3428).cast()) }
    }
    #[doc = "0xd68 - "]
    #[inline(always)]
    pub const fn hw_stat_trigger(self) -> HW_STAT_TRIGGER {
        unsafe { <HW_STAT_TRIGGER>::from_ptr(self.ptr.wrapping_add(3432).cast()) }
    }
    #[doc = "0xd6c - "]
    #[inline(always)]
    pub const fn hw_stat_tx_hung(self) -> HW_STAT_TX_HUNG {
        unsafe { <HW_STAT_TX_HUNG>::from_ptr(self.ptr.wrapping_add(3436).cast()) }
    }
    #[doc = "0xd70 - "]
    #[inline(always)]
    pub const fn hw_stat_panic(self) -> HW_STAT_PANIC {
        unsafe { <HW_STAT_PANIC>::from_ptr(self.ptr.wrapping_add(3440).cast()) }
    }
    #[doc = "0x1168..0x117c - PLCP1"]
    #[inline(always)]
    pub const fn plcp1(self, n: usize) -> PLCP1 {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <PLCP1>::from_ptr(self.ptr.wrapping_add(4456 + n * 60).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1168..0x117c - PLCP1"]
    #[inline(always)]
    pub fn plcp1_iter(self) -> crate::ArrayIter<PLCP1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4456), 60, 5) }
    }
    #[doc = "0x116c..0x1180 - PLCP2"]
    #[inline(always)]
    pub const fn plcp2(self, n: usize) -> PLCP2 {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <PLCP2>::from_ptr(self.ptr.wrapping_add(4460 + n * 60).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x116c..0x1180 - PLCP2"]
    #[inline(always)]
    pub fn plcp2_iter(self) -> crate::ArrayIter<PLCP2> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4460), 60, 5) }
    }
    #[doc = "0x1170..0x1184 - HT-SIG field in HT preamble"]
    #[inline(always)]
    pub const fn ht_sig(self, n: usize) -> HT_SIG {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <HT_SIG>::from_ptr(self.ptr.wrapping_add(4464 + n * 60).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1170..0x1184 - HT-SIG field in HT preamble"]
    #[inline(always)]
    pub fn ht_sig_iter(self) -> crate::ArrayIter<HT_SIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4464), 60, 5) }
    }
    #[doc = "0x1174..0x1188 - exact meaning and name unknown, related to HT"]
    #[inline(always)]
    pub const fn ht_unknown(self, n: usize) -> HT_UNKNOWN {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <HT_UNKNOWN>::from_ptr(self.ptr.wrapping_add(4468 + n * 60).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1174..0x1188 - exact meaning and name unknown, related to HT"]
    #[inline(always)]
    pub fn ht_unknown_iter(self) -> crate::ArrayIter<HT_UNKNOWN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4468), 60, 5) }
    }
    #[doc = "0x1178..0x118c - duration of the frame exchange"]
    #[inline(always)]
    pub const fn duration(self, n: usize) -> DURATION {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <DURATION>::from_ptr(self.ptr.wrapping_add(4472 + n * 60).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1178..0x118c - duration of the frame exchange"]
    #[inline(always)]
    pub fn duration_iter(self) -> crate::ArrayIter<DURATION> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4472), 60, 5) }
    }
    #[doc = "0x1180..0x1194 - "]
    #[inline(always)]
    pub const fn pmd(self, n: usize) -> PMD {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <PMD>::from_ptr(self.ptr.wrapping_add(4480 + n * 60).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1180..0x1194 - "]
    #[inline(always)]
    pub fn pmd_iter(self) -> crate::ArrayIter<PMD> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4480), 60, 5) }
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
}
#[doc = "Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for two interfaces."]
pub use self::filter_bank::FILTER_BANK;
#[doc = r"Cluster"]
#[doc = "Filter banks for frame reception. Bank zero is for the BSSID and bank one for the RA. Each filter bank has registers for two interfaces."]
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
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_rx_success::R), [`W`](hw_stat_rx_success::W)."]
pub type HW_STAT_RX_SUCCESS = crate::Reg<hw_stat_rx_success::HW_STAT_RX_SUCCESS_SPEC>;
#[doc = ""]
pub mod hw_stat_rx_success;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_rx_end::R), [`W`](hw_stat_rx_end::W)."]
pub type HW_STAT_RX_END = crate::Reg<hw_stat_rx_end::HW_STAT_RX_END_SPEC>;
#[doc = ""]
pub mod hw_stat_rx_end;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_hop_err::R), [`W`](hw_stat_hop_err::W)."]
pub type HW_STAT_HOP_ERR = crate::Reg<hw_stat_hop_err::HW_STAT_HOP_ERR_SPEC>;
#[doc = ""]
pub mod hw_stat_hop_err;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_full2::R), [`W`](hw_stat_full2::W)."]
pub type HW_STAT_FULL2 = crate::Reg<hw_stat_full2::HW_STAT_FULL2_SPEC>;
#[doc = ""]
pub mod hw_stat_full2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_block_err::R), [`W`](hw_stat_block_err::W)."]
pub type HW_STAT_BLOCK_ERR = crate::Reg<hw_stat_block_err::HW_STAT_BLOCK_ERR_SPEC>;
#[doc = ""]
pub mod hw_stat_block_err;
#[doc = "Control registers for hardware crypto"]
pub use self::crypto_control::CRYPTO_CONTROL;
#[doc = r"Cluster"]
#[doc = "Control registers for hardware crypto"]
pub mod crypto_control;
#[doc = "Current value of the MAC timer\n\nRead-write, reset value `0`. Fields: [`R`](mac_time::R), [`W`](mac_time::W)."]
pub type MAC_TIME = crate::Reg<mac_time::MAC_TIME_SPEC>;
#[doc = "Current value of the MAC timer"]
pub mod mac_time;
#[doc = "Status and clear for the Wi-Fi MAC interrupt"]
pub use self::mac_interrupt::MAC_INTERRUPT;
#[doc = r"Cluster"]
#[doc = "Status and clear for the Wi-Fi MAC interrupt"]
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
#[doc = "PLCP2\n\nRead-write, reset value `0`. Fields: [`R`](plcp2::R), [`W`](plcp2::W)."]
pub type PLCP2 = crate::Reg<plcp2::PLCP2_SPEC>;
#[doc = "PLCP2"]
pub mod plcp2;
#[doc = "HT-SIG field in HT preamble\n\nRead-write, reset value `0`. Fields: [`R`](ht_sig::R), [`W`](ht_sig::W)."]
pub type HT_SIG = crate::Reg<ht_sig::HT_SIG_SPEC>;
#[doc = "HT-SIG field in HT preamble"]
pub mod ht_sig;
#[doc = "exact meaning and name unknown, related to HT\n\nRead-write, reset value `0`. Fields: [`R`](ht_unknown::R), [`W`](ht_unknown::W)."]
pub type HT_UNKNOWN = crate::Reg<ht_unknown::HT_UNKNOWN_SPEC>;
#[doc = "exact meaning and name unknown, related to HT"]
pub mod ht_unknown;
#[doc = "duration of the frame exchange\n\nRead-write, reset value `0`. Fields: [`R`](duration::R), [`W`](duration::W)."]
pub type DURATION = crate::Reg<duration::DURATION_SPEC>;
#[doc = "duration of the frame exchange"]
pub mod duration;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pmd::R), [`W`](pmd::W)."]
pub type PMD = crate::Reg<pmd::PMD_SPEC>;
#[doc = ""]
pub mod pmd;
#[doc = "Cryptographic keys for MPDU encapsulation and decapsulation"]
pub use self::crypto_key_slot::CRYPTO_KEY_SLOT;
#[doc = r"Cluster"]
#[doc = "Cryptographic keys for MPDU encapsulation and decapsulation"]
pub mod crypto_key_slot;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_tx_rts::R), [`W`](hw_stat_tx_rts::W)."]
pub type HW_STAT_TX_RTS = crate::Reg<hw_stat_tx_rts::HW_STAT_TX_RTS_SPEC>;
#[doc = ""]
pub mod hw_stat_tx_rts;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_tx_cts::R), [`W`](hw_stat_tx_cts::W)."]
pub type HW_STAT_TX_CTS = crate::Reg<hw_stat_tx_cts::HW_STAT_TX_CTS_SPEC>;
#[doc = ""]
pub mod hw_stat_tx_cts;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_tx_ack::R), [`W`](hw_stat_tx_ack::W)."]
pub type HW_STAT_TX_ACK = crate::Reg<hw_stat_tx_ack::HW_STAT_TX_ACK_SPEC>;
#[doc = ""]
pub mod hw_stat_tx_ack;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_trcts::R), [`W`](hw_stat_trcts::W)."]
pub type HW_STAT_TRCTS = crate::Reg<hw_stat_trcts::HW_STAT_TRCTS_SPEC>;
#[doc = ""]
pub mod hw_stat_trcts;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_trigger::R), [`W`](hw_stat_trigger::W)."]
pub type HW_STAT_TRIGGER = crate::Reg<hw_stat_trigger::HW_STAT_TRIGGER_SPEC>;
#[doc = ""]
pub mod hw_stat_trigger;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_tx_hung::R), [`W`](hw_stat_tx_hung::W)."]
pub type HW_STAT_TX_HUNG = crate::Reg<hw_stat_tx_hung::HW_STAT_TX_HUNG_SPEC>;
#[doc = ""]
pub mod hw_stat_tx_hung;
#[doc = "Read-write, reset value `0`. Fields: [`R`](hw_stat_panic::R), [`W`](hw_stat_panic::W)."]
pub type HW_STAT_PANIC = crate::Reg<hw_stat_panic::HW_STAT_PANIC_SPEC>;
#[doc = ""]
pub mod hw_stat_panic;
