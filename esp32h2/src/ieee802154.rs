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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn command(self) -> COMMAND {
        unsafe { <COMMAND>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn ctrl_cfg(self) -> CTRL_CFG {
        unsafe { <CTRL_CFG>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08..0x48 - Cluster INF%s, containing INF?_EXTEND_ADDR0, INF?_EXTEND_ADDR1, INF?_PAN_ID, INF?_SHORT_ADDR"]
    #[inline(always)]
    pub const fn inf(self, n: usize) -> INF {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <INF>::from_ptr(self.ptr.wrapping_add(8 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x48 - Cluster INF%s, containing INF?_EXTEND_ADDR0, INF?_EXTEND_ADDR1, INF?_PAN_ID, INF?_SHORT_ADDR"]
    #[inline(always)]
    pub fn inf_iter(self) -> crate::ArrayIter<INF> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8), 16, 4) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn channel(self) -> CHANNEL {
        unsafe { <CHANNEL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn tx_power(self) -> TX_POWER {
        unsafe { <TX_POWER>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn ed_scan_duration(self) -> ED_SCAN_DURATION {
        unsafe { <ED_SCAN_DURATION>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn ed_scan_cfg(self) -> ED_SCAN_CFG {
        unsafe { <ED_SCAN_CFG>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn ifs(self) -> IFS {
        unsafe { <IFS>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn ack_timeout(self) -> ACK_TIMEOUT {
        unsafe { <ACK_TIMEOUT>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn event_en(self) -> EVENT_EN {
        unsafe { <EVENT_EN>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn event_status(self) -> EVENT_STATUS {
        unsafe { <EVENT_STATUS>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn rx_abort_intr_ctrl(self) -> RX_ABORT_INTR_CTRL {
        unsafe { <RX_ABORT_INTR_CTRL>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn ack_frame_pending_en(self) -> ACK_FRAME_PENDING_EN {
        unsafe { <ACK_FRAME_PENDING_EN>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn coex_pti(self) -> COEX_PTI {
        unsafe { <COEX_PTI>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn core_dummy_data(self) -> CORE_DUMMY_DATA {
        unsafe { <CORE_DUMMY_DATA>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - "]
    #[inline(always)]
    pub const fn tx_abort_interrupt_control(self) -> TX_ABORT_INTERRUPT_CONTROL {
        unsafe { <TX_ABORT_INTERRUPT_CONTROL>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn enhance_ack_cfg(self) -> ENHANCE_ACK_CFG {
        unsafe { <ENHANCE_ACK_CFG>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn rx_status(self) -> RX_STATUS {
        unsafe { <RX_STATUS>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn tx_status(self) -> TX_STATUS {
        unsafe { <TX_STATUS>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn txrx_status(self) -> TXRX_STATUS {
        unsafe { <TXRX_STATUS>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn tx_ccm_schedule_status(self) -> TX_CCM_SCHEDULE_STATUS {
        unsafe { <TX_CCM_SCHEDULE_STATUS>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn core_gck_cfg(self) -> CORE_GCK_CFG {
        unsafe { <CORE_GCK_CFG>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - "]
    #[inline(always)]
    pub const fn test_control(self) -> TEST_CONTROL {
        unsafe { <TEST_CONTROL>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn dtm_config(self) -> DTM_CONFIG {
        unsafe { <DTM_CONFIG>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn dtm_tx_pkt_config(self) -> DTM_TX_PKT_CONFIG {
        unsafe { <DTM_TX_PKT_CONFIG>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn dtm_pkt_counter(self) -> DTM_PKT_COUNTER {
        unsafe { <DTM_PKT_COUNTER>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn rx_length(self) -> RX_LENGTH {
        unsafe { <RX_LENGTH>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8..0xb8 - Cluster TIME%s, containing TIME?_THRESHOLD, TIME?_VALUE"]
    #[inline(always)]
    pub const fn time(self, n: usize) -> TIME {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <TIME>::from_ptr(self.ptr.wrapping_add(168 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa8..0xb8 - Cluster TIME%s, containing TIME?_THRESHOLD, TIME?_VALUE"]
    #[inline(always)]
    pub fn time_iter(self) -> crate::ArrayIter<TIME> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(168), 8, 2) }
    }
    #[doc = "0xb8 - "]
    #[inline(always)]
    pub const fn clk_counter_match_val(self) -> CLK_COUNTER_MATCH_VAL {
        unsafe { <CLK_COUNTER_MATCH_VAL>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - "]
    #[inline(always)]
    pub const fn clk_counter(self) -> CLK_COUNTER {
        unsafe { <CLK_COUNTER>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn ifs_counter(self) -> IFS_COUNTER {
        unsafe { <IFS_COUNTER>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - "]
    #[inline(always)]
    pub const fn sfd_wait_symbol(self) -> SFD_WAIT_SYMBOL {
        unsafe { <SFD_WAIT_SYMBOL>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - "]
    #[inline(always)]
    pub const fn txrx_path_delay(self) -> TXRX_PATH_DELAY {
        unsafe { <TXRX_PATH_DELAY>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - "]
    #[inline(always)]
    pub const fn bb_clk(self) -> BB_CLK {
        unsafe { <BB_CLK>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - "]
    #[inline(always)]
    pub const fn txdma_addr(self) -> TXDMA_ADDR {
        unsafe { <TXDMA_ADDR>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - "]
    #[inline(always)]
    pub const fn txdma_ctrl_state(self) -> TXDMA_CTRL_STATE {
        unsafe { <TXDMA_CTRL_STATE>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - "]
    #[inline(always)]
    pub const fn txdma_err(self) -> TXDMA_ERR {
        unsafe { <TXDMA_ERR>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xe0 - "]
    #[inline(always)]
    pub const fn rxdma_addr(self) -> RXDMA_ADDR {
        unsafe { <RXDMA_ADDR>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - "]
    #[inline(always)]
    pub const fn rxdma_ctrl_state(self) -> RXDMA_CTRL_STATE {
        unsafe { <RXDMA_CTRL_STATE>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - "]
    #[inline(always)]
    pub const fn rxdma_err(self) -> RXDMA_ERR {
        unsafe { <RXDMA_ERR>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xf0 - "]
    #[inline(always)]
    pub const fn dma_gck_cfg(self) -> DMA_GCK_CFG {
        unsafe { <DMA_GCK_CFG>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - "]
    #[inline(always)]
    pub const fn dma_dummy(self) -> DMA_DUMMY {
        unsafe { <DMA_DUMMY>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0x100 - "]
    #[inline(always)]
    pub const fn paon_delay(self) -> PAON_DELAY {
        unsafe { <PAON_DELAY>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - "]
    #[inline(always)]
    pub const fn txon_delay(self) -> TXON_DELAY {
        unsafe { <TXON_DELAY>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - "]
    #[inline(always)]
    pub const fn txen_stop_delay(self) -> TXEN_STOP_DELAY {
        unsafe { <TXEN_STOP_DELAY>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - "]
    #[inline(always)]
    pub const fn txoff_delay(self) -> TXOFF_DELAY {
        unsafe { <TXOFF_DELAY>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - "]
    #[inline(always)]
    pub const fn rxon_delay(self) -> RXON_DELAY {
        unsafe { <RXON_DELAY>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - "]
    #[inline(always)]
    pub const fn txrx_switch_delay(self) -> TXRX_SWITCH_DELAY {
        unsafe { <TXRX_SWITCH_DELAY>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - "]
    #[inline(always)]
    pub const fn cont_rx_delay(self) -> CONT_RX_DELAY {
        unsafe { <CONT_RX_DELAY>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - "]
    #[inline(always)]
    pub const fn dcdc_ctrl(self) -> DCDC_CTRL {
        unsafe { <DCDC_CTRL>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - "]
    #[inline(always)]
    pub const fn debug_ctrl(self) -> DEBUG_CTRL {
        unsafe { <DEBUG_CTRL>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x128 - "]
    #[inline(always)]
    pub const fn sec_ctrl(self) -> SEC_CTRL {
        unsafe { <SEC_CTRL>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - "]
    #[inline(always)]
    pub const fn sec_extend_address0(self) -> SEC_EXTEND_ADDRESS0 {
        unsafe { <SEC_EXTEND_ADDRESS0>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - "]
    #[inline(always)]
    pub const fn sec_extend_address1(self) -> SEC_EXTEND_ADDRESS1 {
        unsafe { <SEC_EXTEND_ADDRESS1>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134..0x144 - "]
    #[inline(always)]
    pub const fn sec_key(self, n: usize) -> SEC_KEY {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SEC_KEY>::from_ptr(self.ptr.wrapping_add(308 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x134..0x144 - "]
    #[inline(always)]
    pub fn sec_key_iter(self) -> crate::ArrayIter<SEC_KEY> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(308), 4, 4) }
    }
    #[doc = "0x144 - "]
    #[inline(always)]
    pub const fn sfd_timeout_cnt(self) -> SFD_TIMEOUT_CNT {
        unsafe { <SFD_TIMEOUT_CNT>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - "]
    #[inline(always)]
    pub const fn crc_error_cnt(self) -> CRC_ERROR_CNT {
        unsafe { <CRC_ERROR_CNT>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - "]
    #[inline(always)]
    pub const fn ed_abort_cnt(self) -> ED_ABORT_CNT {
        unsafe { <ED_ABORT_CNT>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - "]
    #[inline(always)]
    pub const fn cca_fail_cnt(self) -> CCA_FAIL_CNT {
        unsafe { <CCA_FAIL_CNT>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - "]
    #[inline(always)]
    pub const fn rx_filter_fail_cnt(self) -> RX_FILTER_FAIL_CNT {
        unsafe { <RX_FILTER_FAIL_CNT>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - "]
    #[inline(always)]
    pub const fn no_rss_detect_cnt(self) -> NO_RSS_DETECT_CNT {
        unsafe { <NO_RSS_DETECT_CNT>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - "]
    #[inline(always)]
    pub const fn rx_abort_coex_cnt(self) -> RX_ABORT_COEX_CNT {
        unsafe { <RX_ABORT_COEX_CNT>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - "]
    #[inline(always)]
    pub const fn rx_restart_cnt(self) -> RX_RESTART_CNT {
        unsafe { <RX_RESTART_CNT>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - "]
    #[inline(always)]
    pub const fn tx_ack_abort_coex_cnt(self) -> TX_ACK_ABORT_COEX_CNT {
        unsafe { <TX_ACK_ABORT_COEX_CNT>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - "]
    #[inline(always)]
    pub const fn ed_scan_coex_cnt(self) -> ED_SCAN_COEX_CNT {
        unsafe { <ED_SCAN_COEX_CNT>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - "]
    #[inline(always)]
    pub const fn rx_ack_abort_coex_cnt(self) -> RX_ACK_ABORT_COEX_CNT {
        unsafe { <RX_ACK_ABORT_COEX_CNT>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - "]
    #[inline(always)]
    pub const fn rx_ack_timeout_cnt(self) -> RX_ACK_TIMEOUT_CNT {
        unsafe { <RX_ACK_TIMEOUT_CNT>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - "]
    #[inline(always)]
    pub const fn tx_break_coex_cnt(self) -> TX_BREAK_COEX_CNT {
        unsafe { <TX_BREAK_COEX_CNT>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - "]
    #[inline(always)]
    pub const fn tx_security_error_cnt(self) -> TX_SECURITY_ERROR_CNT {
        unsafe { <TX_SECURITY_ERROR_CNT>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - "]
    #[inline(always)]
    pub const fn cca_busy_cnt(self) -> CCA_BUSY_CNT {
        unsafe { <CCA_BUSY_CNT>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - "]
    #[inline(always)]
    pub const fn error_cnt_clear(self) -> ERROR_CNT_CLEAR {
        unsafe { <ERROR_CNT_CLEAR>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - "]
    #[inline(always)]
    pub const fn debug_sel_cfg0(self) -> DEBUG_SEL_CFG0 {
        unsafe { <DEBUG_SEL_CFG0>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - "]
    #[inline(always)]
    pub const fn debug_sel_cfg1(self) -> DEBUG_SEL_CFG1 {
        unsafe { <DEBUG_SEL_CFG1>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - Version control register"]
    #[inline(always)]
    pub const fn mac_date(self) -> MAC_DATE {
        unsafe { <MAC_DATE>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](command::R), [`W`](command::W)."]
pub type COMMAND = crate::Reg<command::COMMAND_SPEC>;
#[doc = ""]
pub mod command;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ctrl_cfg::R), [`W`](ctrl_cfg::W)."]
pub type CTRL_CFG = crate::Reg<ctrl_cfg::CTRL_CFG_SPEC>;
#[doc = ""]
pub mod ctrl_cfg;
#[doc = "Cluster INF%s, containing INF?_EXTEND_ADDR0, INF?_EXTEND_ADDR1, INF?_PAN_ID, INF?_SHORT_ADDR"]
pub use self::inf::INF;
#[doc = r"Cluster"]
#[doc = "Cluster INF%s, containing INF?_EXTEND_ADDR0, INF?_EXTEND_ADDR1, INF?_PAN_ID, INF?_SHORT_ADDR"]
pub mod inf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](channel::R), [`W`](channel::W)."]
pub type CHANNEL = crate::Reg<channel::CHANNEL_SPEC>;
#[doc = ""]
pub mod channel;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tx_power::R), [`W`](tx_power::W)."]
pub type TX_POWER = crate::Reg<tx_power::TX_POWER_SPEC>;
#[doc = ""]
pub mod tx_power;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ed_scan_duration::R), [`W`](ed_scan_duration::W)."]
pub type ED_SCAN_DURATION = crate::Reg<ed_scan_duration::ED_SCAN_DURATION_SPEC>;
#[doc = ""]
pub mod ed_scan_duration;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ed_scan_cfg::R), [`W`](ed_scan_cfg::W)."]
pub type ED_SCAN_CFG = crate::Reg<ed_scan_cfg::ED_SCAN_CFG_SPEC>;
#[doc = ""]
pub mod ed_scan_cfg;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ifs::R), [`W`](ifs::W)."]
pub type IFS = crate::Reg<ifs::IFS_SPEC>;
#[doc = ""]
pub mod ifs;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ack_timeout::R), [`W`](ack_timeout::W)."]
pub type ACK_TIMEOUT = crate::Reg<ack_timeout::ACK_TIMEOUT_SPEC>;
#[doc = ""]
pub mod ack_timeout;
#[doc = "Read-write, reset value `0`. Fields: [`R`](event_en::R), [`W`](event_en::W)."]
pub type EVENT_EN = crate::Reg<event_en::EVENT_EN_SPEC>;
#[doc = ""]
pub mod event_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](event_status::R), [`W`](event_status::W)."]
pub type EVENT_STATUS = crate::Reg<event_status::EVENT_STATUS_SPEC>;
#[doc = ""]
pub mod event_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rx_abort_intr_ctrl::R), [`W`](rx_abort_intr_ctrl::W)."]
pub type RX_ABORT_INTR_CTRL = crate::Reg<rx_abort_intr_ctrl::RX_ABORT_INTR_CTRL_SPEC>;
#[doc = ""]
pub mod rx_abort_intr_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ack_frame_pending_en::R), [`W`](ack_frame_pending_en::W)."]
pub type ACK_FRAME_PENDING_EN = crate::Reg<ack_frame_pending_en::ACK_FRAME_PENDING_EN_SPEC>;
#[doc = ""]
pub mod ack_frame_pending_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](coex_pti::R), [`W`](coex_pti::W)."]
pub type COEX_PTI = crate::Reg<coex_pti::COEX_PTI_SPEC>;
#[doc = ""]
pub mod coex_pti;
#[doc = "Read-write, reset value `0`. Fields: [`R`](core_dummy_data::R), [`W`](core_dummy_data::W)."]
pub type CORE_DUMMY_DATA = crate::Reg<core_dummy_data::CORE_DUMMY_DATA_SPEC>;
#[doc = ""]
pub mod core_dummy_data;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tx_abort_interrupt_control::R), [`W`](tx_abort_interrupt_control::W)."]
pub type TX_ABORT_INTERRUPT_CONTROL =
    crate::Reg<tx_abort_interrupt_control::TX_ABORT_INTERRUPT_CONTROL_SPEC>;
#[doc = ""]
pub mod tx_abort_interrupt_control;
#[doc = "Read-write, reset value `0`. Fields: [`R`](enhance_ack_cfg::R), [`W`](enhance_ack_cfg::W)."]
pub type ENHANCE_ACK_CFG = crate::Reg<enhance_ack_cfg::ENHANCE_ACK_CFG_SPEC>;
#[doc = ""]
pub mod enhance_ack_cfg;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rx_status::R), [`W`](rx_status::W)."]
pub type RX_STATUS = crate::Reg<rx_status::RX_STATUS_SPEC>;
#[doc = ""]
pub mod rx_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tx_status::R), [`W`](tx_status::W)."]
pub type TX_STATUS = crate::Reg<tx_status::TX_STATUS_SPEC>;
#[doc = ""]
pub mod tx_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](txrx_status::R), [`W`](txrx_status::W)."]
pub type TXRX_STATUS = crate::Reg<txrx_status::TXRX_STATUS_SPEC>;
#[doc = ""]
pub mod txrx_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tx_ccm_schedule_status::R), [`W`](tx_ccm_schedule_status::W)."]
pub type TX_CCM_SCHEDULE_STATUS = crate::Reg<tx_ccm_schedule_status::TX_CCM_SCHEDULE_STATUS_SPEC>;
#[doc = ""]
pub mod tx_ccm_schedule_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](core_gck_cfg::R), [`W`](core_gck_cfg::W)."]
pub type CORE_GCK_CFG = crate::Reg<core_gck_cfg::CORE_GCK_CFG_SPEC>;
#[doc = ""]
pub mod core_gck_cfg;
#[doc = "Read-write, reset value `0`. Fields: [`R`](test_control::R), [`W`](test_control::W)."]
pub type TEST_CONTROL = crate::Reg<test_control::TEST_CONTROL_SPEC>;
#[doc = ""]
pub mod test_control;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dtm_config::R), [`W`](dtm_config::W)."]
pub type DTM_CONFIG = crate::Reg<dtm_config::DTM_CONFIG_SPEC>;
#[doc = ""]
pub mod dtm_config;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dtm_tx_pkt_config::R), [`W`](dtm_tx_pkt_config::W)."]
pub type DTM_TX_PKT_CONFIG = crate::Reg<dtm_tx_pkt_config::DTM_TX_PKT_CONFIG_SPEC>;
#[doc = ""]
pub mod dtm_tx_pkt_config;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dtm_pkt_counter::R), [`W`](dtm_pkt_counter::W)."]
pub type DTM_PKT_COUNTER = crate::Reg<dtm_pkt_counter::DTM_PKT_COUNTER_SPEC>;
#[doc = ""]
pub mod dtm_pkt_counter;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rx_length::R), [`W`](rx_length::W)."]
pub type RX_LENGTH = crate::Reg<rx_length::RX_LENGTH_SPEC>;
#[doc = ""]
pub mod rx_length;
#[doc = "Cluster TIME%s, containing TIME?_THRESHOLD, TIME?_VALUE"]
pub use self::time::TIME;
#[doc = r"Cluster"]
#[doc = "Cluster TIME%s, containing TIME?_THRESHOLD, TIME?_VALUE"]
pub mod time;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clk_counter_match_val::R), [`W`](clk_counter_match_val::W)."]
pub type CLK_COUNTER_MATCH_VAL = crate::Reg<clk_counter_match_val::CLK_COUNTER_MATCH_VAL_SPEC>;
#[doc = ""]
pub mod clk_counter_match_val;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clk_counter::R), [`W`](clk_counter::W)."]
pub type CLK_COUNTER = crate::Reg<clk_counter::CLK_COUNTER_SPEC>;
#[doc = ""]
pub mod clk_counter;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ifs_counter::R), [`W`](ifs_counter::W)."]
pub type IFS_COUNTER = crate::Reg<ifs_counter::IFS_COUNTER_SPEC>;
#[doc = ""]
pub mod ifs_counter;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sfd_wait_symbol::R), [`W`](sfd_wait_symbol::W)."]
pub type SFD_WAIT_SYMBOL = crate::Reg<sfd_wait_symbol::SFD_WAIT_SYMBOL_SPEC>;
#[doc = ""]
pub mod sfd_wait_symbol;
#[doc = "Read-write, reset value `0`. Fields: [`R`](txrx_path_delay::R), [`W`](txrx_path_delay::W)."]
pub type TXRX_PATH_DELAY = crate::Reg<txrx_path_delay::TXRX_PATH_DELAY_SPEC>;
#[doc = ""]
pub mod txrx_path_delay;
#[doc = "Read-write, reset value `0`. Fields: [`R`](bb_clk::R), [`W`](bb_clk::W)."]
pub type BB_CLK = crate::Reg<bb_clk::BB_CLK_SPEC>;
#[doc = ""]
pub mod bb_clk;
#[doc = "Read-write, reset value `0`. Fields: [`R`](txdma_addr::R), [`W`](txdma_addr::W)."]
pub type TXDMA_ADDR = crate::Reg<txdma_addr::TXDMA_ADDR_SPEC>;
#[doc = ""]
pub mod txdma_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](txdma_ctrl_state::R), [`W`](txdma_ctrl_state::W)."]
pub type TXDMA_CTRL_STATE = crate::Reg<txdma_ctrl_state::TXDMA_CTRL_STATE_SPEC>;
#[doc = ""]
pub mod txdma_ctrl_state;
#[doc = "Read-write, reset value `0`. Fields: [`R`](txdma_err::R), [`W`](txdma_err::W)."]
pub type TXDMA_ERR = crate::Reg<txdma_err::TXDMA_ERR_SPEC>;
#[doc = ""]
pub mod txdma_err;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rxdma_addr::R), [`W`](rxdma_addr::W)."]
pub type RXDMA_ADDR = crate::Reg<rxdma_addr::RXDMA_ADDR_SPEC>;
#[doc = ""]
pub mod rxdma_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rxdma_ctrl_state::R), [`W`](rxdma_ctrl_state::W)."]
pub type RXDMA_CTRL_STATE = crate::Reg<rxdma_ctrl_state::RXDMA_CTRL_STATE_SPEC>;
#[doc = ""]
pub mod rxdma_ctrl_state;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rxdma_err::R), [`W`](rxdma_err::W)."]
pub type RXDMA_ERR = crate::Reg<rxdma_err::RXDMA_ERR_SPEC>;
#[doc = ""]
pub mod rxdma_err;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dma_gck_cfg::R), [`W`](dma_gck_cfg::W)."]
pub type DMA_GCK_CFG = crate::Reg<dma_gck_cfg::DMA_GCK_CFG_SPEC>;
#[doc = ""]
pub mod dma_gck_cfg;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dma_dummy::R), [`W`](dma_dummy::W)."]
pub type DMA_DUMMY = crate::Reg<dma_dummy::DMA_DUMMY_SPEC>;
#[doc = ""]
pub mod dma_dummy;
#[doc = "Read-write, reset value `0`. Fields: [`R`](paon_delay::R), [`W`](paon_delay::W)."]
pub type PAON_DELAY = crate::Reg<paon_delay::PAON_DELAY_SPEC>;
#[doc = ""]
pub mod paon_delay;
#[doc = "Read-write, reset value `0`. Fields: [`R`](txon_delay::R), [`W`](txon_delay::W)."]
pub type TXON_DELAY = crate::Reg<txon_delay::TXON_DELAY_SPEC>;
#[doc = ""]
pub mod txon_delay;
#[doc = "Read-write, reset value `0`. Fields: [`R`](txen_stop_delay::R), [`W`](txen_stop_delay::W)."]
pub type TXEN_STOP_DELAY = crate::Reg<txen_stop_delay::TXEN_STOP_DELAY_SPEC>;
#[doc = ""]
pub mod txen_stop_delay;
#[doc = "Read-write, reset value `0`. Fields: [`R`](txoff_delay::R), [`W`](txoff_delay::W)."]
pub type TXOFF_DELAY = crate::Reg<txoff_delay::TXOFF_DELAY_SPEC>;
#[doc = ""]
pub mod txoff_delay;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rxon_delay::R), [`W`](rxon_delay::W)."]
pub type RXON_DELAY = crate::Reg<rxon_delay::RXON_DELAY_SPEC>;
#[doc = ""]
pub mod rxon_delay;
#[doc = "Read-write, reset value `0`. Fields: [`R`](txrx_switch_delay::R), [`W`](txrx_switch_delay::W)."]
pub type TXRX_SWITCH_DELAY = crate::Reg<txrx_switch_delay::TXRX_SWITCH_DELAY_SPEC>;
#[doc = ""]
pub mod txrx_switch_delay;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cont_rx_delay::R), [`W`](cont_rx_delay::W)."]
pub type CONT_RX_DELAY = crate::Reg<cont_rx_delay::CONT_RX_DELAY_SPEC>;
#[doc = ""]
pub mod cont_rx_delay;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dcdc_ctrl::R), [`W`](dcdc_ctrl::W)."]
pub type DCDC_CTRL = crate::Reg<dcdc_ctrl::DCDC_CTRL_SPEC>;
#[doc = ""]
pub mod dcdc_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](debug_ctrl::R), [`W`](debug_ctrl::W)."]
pub type DEBUG_CTRL = crate::Reg<debug_ctrl::DEBUG_CTRL_SPEC>;
#[doc = ""]
pub mod debug_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sec_ctrl::R), [`W`](sec_ctrl::W)."]
pub type SEC_CTRL = crate::Reg<sec_ctrl::SEC_CTRL_SPEC>;
#[doc = ""]
pub mod sec_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sec_extend_address0::R), [`W`](sec_extend_address0::W)."]
pub type SEC_EXTEND_ADDRESS0 = crate::Reg<sec_extend_address0::SEC_EXTEND_ADDRESS0_SPEC>;
#[doc = ""]
pub mod sec_extend_address0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sec_extend_address1::R), [`W`](sec_extend_address1::W)."]
pub type SEC_EXTEND_ADDRESS1 = crate::Reg<sec_extend_address1::SEC_EXTEND_ADDRESS1_SPEC>;
#[doc = ""]
pub mod sec_extend_address1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sec_key::R), [`W`](sec_key::W)."]
pub type SEC_KEY = crate::Reg<sec_key::SEC_KEY_SPEC>;
#[doc = ""]
pub mod sec_key;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sfd_timeout_cnt::R), [`W`](sfd_timeout_cnt::W)."]
pub type SFD_TIMEOUT_CNT = crate::Reg<sfd_timeout_cnt::SFD_TIMEOUT_CNT_SPEC>;
#[doc = ""]
pub mod sfd_timeout_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](crc_error_cnt::R), [`W`](crc_error_cnt::W)."]
pub type CRC_ERROR_CNT = crate::Reg<crc_error_cnt::CRC_ERROR_CNT_SPEC>;
#[doc = ""]
pub mod crc_error_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ed_abort_cnt::R), [`W`](ed_abort_cnt::W)."]
pub type ED_ABORT_CNT = crate::Reg<ed_abort_cnt::ED_ABORT_CNT_SPEC>;
#[doc = ""]
pub mod ed_abort_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cca_fail_cnt::R), [`W`](cca_fail_cnt::W)."]
pub type CCA_FAIL_CNT = crate::Reg<cca_fail_cnt::CCA_FAIL_CNT_SPEC>;
#[doc = ""]
pub mod cca_fail_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rx_filter_fail_cnt::R), [`W`](rx_filter_fail_cnt::W)."]
pub type RX_FILTER_FAIL_CNT = crate::Reg<rx_filter_fail_cnt::RX_FILTER_FAIL_CNT_SPEC>;
#[doc = ""]
pub mod rx_filter_fail_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](no_rss_detect_cnt::R), [`W`](no_rss_detect_cnt::W)."]
pub type NO_RSS_DETECT_CNT = crate::Reg<no_rss_detect_cnt::NO_RSS_DETECT_CNT_SPEC>;
#[doc = ""]
pub mod no_rss_detect_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rx_abort_coex_cnt::R), [`W`](rx_abort_coex_cnt::W)."]
pub type RX_ABORT_COEX_CNT = crate::Reg<rx_abort_coex_cnt::RX_ABORT_COEX_CNT_SPEC>;
#[doc = ""]
pub mod rx_abort_coex_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rx_restart_cnt::R), [`W`](rx_restart_cnt::W)."]
pub type RX_RESTART_CNT = crate::Reg<rx_restart_cnt::RX_RESTART_CNT_SPEC>;
#[doc = ""]
pub mod rx_restart_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tx_ack_abort_coex_cnt::R), [`W`](tx_ack_abort_coex_cnt::W)."]
pub type TX_ACK_ABORT_COEX_CNT = crate::Reg<tx_ack_abort_coex_cnt::TX_ACK_ABORT_COEX_CNT_SPEC>;
#[doc = ""]
pub mod tx_ack_abort_coex_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ed_scan_coex_cnt::R), [`W`](ed_scan_coex_cnt::W)."]
pub type ED_SCAN_COEX_CNT = crate::Reg<ed_scan_coex_cnt::ED_SCAN_COEX_CNT_SPEC>;
#[doc = ""]
pub mod ed_scan_coex_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rx_ack_abort_coex_cnt::R), [`W`](rx_ack_abort_coex_cnt::W)."]
pub type RX_ACK_ABORT_COEX_CNT = crate::Reg<rx_ack_abort_coex_cnt::RX_ACK_ABORT_COEX_CNT_SPEC>;
#[doc = ""]
pub mod rx_ack_abort_coex_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rx_ack_timeout_cnt::R), [`W`](rx_ack_timeout_cnt::W)."]
pub type RX_ACK_TIMEOUT_CNT = crate::Reg<rx_ack_timeout_cnt::RX_ACK_TIMEOUT_CNT_SPEC>;
#[doc = ""]
pub mod rx_ack_timeout_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tx_break_coex_cnt::R), [`W`](tx_break_coex_cnt::W)."]
pub type TX_BREAK_COEX_CNT = crate::Reg<tx_break_coex_cnt::TX_BREAK_COEX_CNT_SPEC>;
#[doc = ""]
pub mod tx_break_coex_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tx_security_error_cnt::R), [`W`](tx_security_error_cnt::W)."]
pub type TX_SECURITY_ERROR_CNT = crate::Reg<tx_security_error_cnt::TX_SECURITY_ERROR_CNT_SPEC>;
#[doc = ""]
pub mod tx_security_error_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cca_busy_cnt::R), [`W`](cca_busy_cnt::W)."]
pub type CCA_BUSY_CNT = crate::Reg<cca_busy_cnt::CCA_BUSY_CNT_SPEC>;
#[doc = ""]
pub mod cca_busy_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](error_cnt_clear::R), [`W`](error_cnt_clear::W)."]
pub type ERROR_CNT_CLEAR = crate::Reg<error_cnt_clear::ERROR_CNT_CLEAR_SPEC>;
#[doc = ""]
pub mod error_cnt_clear;
#[doc = "Read-write, reset value `0`. Fields: [`R`](debug_sel_cfg0::R), [`W`](debug_sel_cfg0::W)."]
pub type DEBUG_SEL_CFG0 = crate::Reg<debug_sel_cfg0::DEBUG_SEL_CFG0_SPEC>;
#[doc = ""]
pub mod debug_sel_cfg0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](debug_sel_cfg1::R), [`W`](debug_sel_cfg1::W)."]
pub type DEBUG_SEL_CFG1 = crate::Reg<debug_sel_cfg1::DEBUG_SEL_CFG1_SPEC>;
#[doc = ""]
pub mod debug_sel_cfg1;
pub use crate::dma::{date as mac_date, DATE as MAC_DATE};
