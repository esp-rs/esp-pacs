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
    #[doc = "0x00 - COMMAND"]
    #[inline(always)]
    pub const fn command(self) -> COMMAND {
        unsafe { <COMMAND>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - CTRL_CFG"]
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
    #[doc = "0x48 - CHANNEL"]
    #[inline(always)]
    pub const fn channel(self) -> CHANNEL {
        unsafe { <CHANNEL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - TX_POWER"]
    #[inline(always)]
    pub const fn tx_power(self) -> TX_POWER {
        unsafe { <TX_POWER>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - ED_SCAN_DURATION"]
    #[inline(always)]
    pub const fn ed_scan_duration(self) -> ED_SCAN_DURATION {
        unsafe { <ED_SCAN_DURATION>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - ED_SCAN_CFG"]
    #[inline(always)]
    pub const fn ed_scan_cfg(self) -> ED_SCAN_CFG {
        unsafe { <ED_SCAN_CFG>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - IFS"]
    #[inline(always)]
    pub const fn ifs(self) -> IFS {
        unsafe { <IFS>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - ACK_TIMEOUT"]
    #[inline(always)]
    pub const fn ack_timeout(self) -> ACK_TIMEOUT {
        unsafe { <ACK_TIMEOUT>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - EVENT_EN"]
    #[inline(always)]
    pub const fn event_en(self) -> EVENT_EN {
        unsafe { <EVENT_EN>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - EVENT_STATUS"]
    #[inline(always)]
    pub const fn event_status(self) -> EVENT_STATUS {
        unsafe { <EVENT_STATUS>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - RX_ABORT_INTR_CTRL"]
    #[inline(always)]
    pub const fn rx_abort_intr_ctrl(self) -> RX_ABORT_INTR_CTRL {
        unsafe { <RX_ABORT_INTR_CTRL>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - ACK_FRAME_PENDING_EN"]
    #[inline(always)]
    pub const fn ack_frame_pending_en(self) -> ACK_FRAME_PENDING_EN {
        unsafe { <ACK_FRAME_PENDING_EN>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - COEX_PTI"]
    #[inline(always)]
    pub const fn coex_pti(self) -> COEX_PTI {
        unsafe { <COEX_PTI>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x78 - TX_ABORT_INTERRUPT_CONTROL"]
    #[inline(always)]
    pub const fn tx_abort_interrupt_control(self) -> TX_ABORT_INTERRUPT_CONTROL {
        unsafe { <TX_ABORT_INTERRUPT_CONTROL>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - ENHANCE_ACK_CFG"]
    #[inline(always)]
    pub const fn enhance_ack_cfg(self) -> ENHANCE_ACK_CFG {
        unsafe { <ENHANCE_ACK_CFG>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - RX_STATUS"]
    #[inline(always)]
    pub const fn rx_status(self) -> RX_STATUS {
        unsafe { <RX_STATUS>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - TX_STATUS"]
    #[inline(always)]
    pub const fn tx_status(self) -> TX_STATUS {
        unsafe { <TX_STATUS>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - TXRX_STATUS"]
    #[inline(always)]
    pub const fn txrx_status(self) -> TXRX_STATUS {
        unsafe { <TXRX_STATUS>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - TX_CCM_SCHEDULE_STATUS"]
    #[inline(always)]
    pub const fn tx_ccm_schedule_status(self) -> TX_CCM_SCHEDULE_STATUS {
        unsafe { <TX_CCM_SCHEDULE_STATUS>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0xa4 - RX_LENGTH"]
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
    #[doc = "0xb8 - CLK_COUNTER_MATCH_VAL"]
    #[inline(always)]
    pub const fn clk_counter_match_val(self) -> CLK_COUNTER_MATCH_VAL {
        unsafe { <CLK_COUNTER_MATCH_VAL>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - CLK_COUNTER"]
    #[inline(always)]
    pub const fn clk_counter(self) -> CLK_COUNTER {
        unsafe { <CLK_COUNTER>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - IFS_COUNTER"]
    #[inline(always)]
    pub const fn ifs_counter(self) -> IFS_COUNTER {
        unsafe { <IFS_COUNTER>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - SFD_WAIT_SYMBOL"]
    #[inline(always)]
    pub const fn sfd_wait_symbol(self) -> SFD_WAIT_SYMBOL {
        unsafe { <SFD_WAIT_SYMBOL>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - TXRX_PATH_DELAY"]
    #[inline(always)]
    pub const fn txrx_path_delay(self) -> TXRX_PATH_DELAY {
        unsafe { <TXRX_PATH_DELAY>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - BB_CLK"]
    #[inline(always)]
    pub const fn bb_clk(self) -> BB_CLK {
        unsafe { <BB_CLK>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - TXDMA_ADDR"]
    #[inline(always)]
    pub const fn txdma_addr(self) -> TXDMA_ADDR {
        unsafe { <TXDMA_ADDR>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - TXDMA_CTRL_STATE"]
    #[inline(always)]
    pub const fn txdma_ctrl_state(self) -> TXDMA_CTRL_STATE {
        unsafe { <TXDMA_CTRL_STATE>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - TXDMA_ERR"]
    #[inline(always)]
    pub const fn txdma_err(self) -> TXDMA_ERR {
        unsafe { <TXDMA_ERR>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xe0 - RXDMA_ADDR"]
    #[inline(always)]
    pub const fn rxdma_addr(self) -> RXDMA_ADDR {
        unsafe { <RXDMA_ADDR>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - RXDMA_CTRL_STATE"]
    #[inline(always)]
    pub const fn rxdma_ctrl_state(self) -> RXDMA_CTRL_STATE {
        unsafe { <RXDMA_CTRL_STATE>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - RXDMA_ERR"]
    #[inline(always)]
    pub const fn rxdma_err(self) -> RXDMA_ERR {
        unsafe { <RXDMA_ERR>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xf0 - DMA_GCK_CFG"]
    #[inline(always)]
    pub const fn dma_gck_cfg(self) -> DMA_GCK_CFG {
        unsafe { <DMA_GCK_CFG>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - DMA_DUMMY"]
    #[inline(always)]
    pub const fn dma_dummy(self) -> DMA_DUMMY {
        unsafe { <DMA_DUMMY>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0x100 - PAON_DELAY"]
    #[inline(always)]
    pub const fn paon_delay(self) -> PAON_DELAY {
        unsafe { <PAON_DELAY>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - TXON_DELAY"]
    #[inline(always)]
    pub const fn txon_delay(self) -> TXON_DELAY {
        unsafe { <TXON_DELAY>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - TXEN_STOP_DELAY"]
    #[inline(always)]
    pub const fn txen_stop_delay(self) -> TXEN_STOP_DELAY {
        unsafe { <TXEN_STOP_DELAY>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - TXOFF_DELAY"]
    #[inline(always)]
    pub const fn txoff_delay(self) -> TXOFF_DELAY {
        unsafe { <TXOFF_DELAY>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - RXON_DELAY"]
    #[inline(always)]
    pub const fn rxon_delay(self) -> RXON_DELAY {
        unsafe { <RXON_DELAY>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - TXRX_SWITCH_DELAY"]
    #[inline(always)]
    pub const fn txrx_switch_delay(self) -> TXRX_SWITCH_DELAY {
        unsafe { <TXRX_SWITCH_DELAY>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - CONT_RX_DELAY"]
    #[inline(always)]
    pub const fn cont_rx_delay(self) -> CONT_RX_DELAY {
        unsafe { <CONT_RX_DELAY>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - DCDC_CTRL"]
    #[inline(always)]
    pub const fn dcdc_ctrl(self) -> DCDC_CTRL {
        unsafe { <DCDC_CTRL>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - DEBUG_CTRL"]
    #[inline(always)]
    pub const fn debug_ctrl(self) -> DEBUG_CTRL {
        unsafe { <DEBUG_CTRL>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x128 - SEC_CTRL"]
    #[inline(always)]
    pub const fn sec_ctrl(self) -> SEC_CTRL {
        unsafe { <SEC_CTRL>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - SEC_EXTEND_ADDRESS0"]
    #[inline(always)]
    pub const fn sec_extend_address0(self) -> SEC_EXTEND_ADDRESS0 {
        unsafe { <SEC_EXTEND_ADDRESS0>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - SEC_EXTEND_ADDRESS1"]
    #[inline(always)]
    pub const fn sec_extend_address1(self) -> SEC_EXTEND_ADDRESS1 {
        unsafe { <SEC_EXTEND_ADDRESS1>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134..0x144 - SEC_KEY%s"]
    #[inline(always)]
    pub const fn sec_key(self, n: usize) -> SEC_KEY {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SEC_KEY>::from_ptr(self.ptr.wrapping_add(308 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x134..0x144 - SEC_KEY%s"]
    #[inline(always)]
    pub fn sec_key_iter(self) -> crate::ArrayIter<SEC_KEY> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(308), 4, 4) }
    }
    #[doc = "0x144 - SFD_TIMEOUT_CNT"]
    #[inline(always)]
    pub const fn sfd_timeout_cnt(self) -> SFD_TIMEOUT_CNT {
        unsafe { <SFD_TIMEOUT_CNT>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - CRC_ERROR_CNT"]
    #[inline(always)]
    pub const fn crc_error_cnt(self) -> CRC_ERROR_CNT {
        unsafe { <CRC_ERROR_CNT>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - ED_ABORT_CNT"]
    #[inline(always)]
    pub const fn ed_abort_cnt(self) -> ED_ABORT_CNT {
        unsafe { <ED_ABORT_CNT>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - CCA_FAIL_CNT"]
    #[inline(always)]
    pub const fn cca_fail_cnt(self) -> CCA_FAIL_CNT {
        unsafe { <CCA_FAIL_CNT>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - RX_FILTER_FAIL_CNT"]
    #[inline(always)]
    pub const fn rx_filter_fail_cnt(self) -> RX_FILTER_FAIL_CNT {
        unsafe { <RX_FILTER_FAIL_CNT>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - NO_RSS_DETECT_CNT"]
    #[inline(always)]
    pub const fn no_rss_detect_cnt(self) -> NO_RSS_DETECT_CNT {
        unsafe { <NO_RSS_DETECT_CNT>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - RX_ABORT_COEX_CNT"]
    #[inline(always)]
    pub const fn rx_abort_coex_cnt(self) -> RX_ABORT_COEX_CNT {
        unsafe { <RX_ABORT_COEX_CNT>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - RX_RESTART_CNT"]
    #[inline(always)]
    pub const fn rx_restart_cnt(self) -> RX_RESTART_CNT {
        unsafe { <RX_RESTART_CNT>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - TX_ACK_ABORT_COEX_CNT"]
    #[inline(always)]
    pub const fn tx_ack_abort_coex_cnt(self) -> TX_ACK_ABORT_COEX_CNT {
        unsafe { <TX_ACK_ABORT_COEX_CNT>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - ED_SCAN_COEX_CNT"]
    #[inline(always)]
    pub const fn ed_scan_coex_cnt(self) -> ED_SCAN_COEX_CNT {
        unsafe { <ED_SCAN_COEX_CNT>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - RX_ACK_ABORT_COEX_CNT"]
    #[inline(always)]
    pub const fn rx_ack_abort_coex_cnt(self) -> RX_ACK_ABORT_COEX_CNT {
        unsafe { <RX_ACK_ABORT_COEX_CNT>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - RX_ACK_TIMEOUT_CNT"]
    #[inline(always)]
    pub const fn rx_ack_timeout_cnt(self) -> RX_ACK_TIMEOUT_CNT {
        unsafe { <RX_ACK_TIMEOUT_CNT>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - TX_BREAK_COEX_CNT"]
    #[inline(always)]
    pub const fn tx_break_coex_cnt(self) -> TX_BREAK_COEX_CNT {
        unsafe { <TX_BREAK_COEX_CNT>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - TX_SECURITY_ERROR_CNT"]
    #[inline(always)]
    pub const fn tx_security_error_cnt(self) -> TX_SECURITY_ERROR_CNT {
        unsafe { <TX_SECURITY_ERROR_CNT>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - CCA_BUSY_CNT"]
    #[inline(always)]
    pub const fn cca_busy_cnt(self) -> CCA_BUSY_CNT {
        unsafe { <CCA_BUSY_CNT>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - ERROR_CNT_CLEAR"]
    #[inline(always)]
    pub const fn error_cnt_clear(self) -> ERROR_CNT_CLEAR {
        unsafe { <ERROR_CNT_CLEAR>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - DEBUG_SEL_CFG0"]
    #[inline(always)]
    pub const fn debug_sel_cfg0(self) -> DEBUG_SEL_CFG0 {
        unsafe { <DEBUG_SEL_CFG0>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - DEBUG_SEL_CFG1"]
    #[inline(always)]
    pub const fn debug_sel_cfg1(self) -> DEBUG_SEL_CFG1 {
        unsafe { <DEBUG_SEL_CFG1>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - RX_TIMEOUT_TARGET_CNT"]
    #[inline(always)]
    pub const fn rx_timeout_target_cnt(self) -> RX_TIMEOUT_TARGET_CNT {
        unsafe { <RX_TIMEOUT_TARGET_CNT>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - MODSLP_CONFIG"]
    #[inline(always)]
    pub const fn modslp_config(self) -> MODSLP_CONFIG {
        unsafe { <MODSLP_CONFIG>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - MODSLP_STATUS"]
    #[inline(always)]
    pub const fn modslp_status(self) -> MODSLP_STATUS {
        unsafe { <MODSLP_STATUS>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - MODSLP_WW"]
    #[inline(always)]
    pub const fn modslp_ww(self) -> MODSLP_WW {
        unsafe { <MODSLP_WW>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - MODSLP_INTR_WAKE_CONFIG"]
    #[inline(always)]
    pub const fn modslp_intr_wake_config(self) -> MODSLP_INTR_WAKE_CONFIG {
        unsafe { <MODSLP_INTR_WAKE_CONFIG>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - MAC_DATE"]
    #[inline(always)]
    pub const fn mac_date(self) -> MAC_DATE {
        unsafe { <MAC_DATE>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
}
#[doc = "COMMAND\n\nRead-write, reset value `0`. Fields: [`R`](command::R), [`W`](command::W)."]
pub type COMMAND = crate::Reg<command::COMMAND_SPEC>;
#[doc = "COMMAND"]
pub mod command;
#[doc = "CTRL_CFG\n\nRead-write, reset value `0`. Fields: [`R`](ctrl_cfg::R), [`W`](ctrl_cfg::W)."]
pub type CTRL_CFG = crate::Reg<ctrl_cfg::CTRL_CFG_SPEC>;
#[doc = "CTRL_CFG"]
pub mod ctrl_cfg;
#[doc = "Cluster INF%s, containing INF?_EXTEND_ADDR0, INF?_EXTEND_ADDR1, INF?_PAN_ID, INF?_SHORT_ADDR"]
pub use self::inf::INF;
#[doc = r"Cluster"]
#[doc = "Cluster INF%s, containing INF?_EXTEND_ADDR0, INF?_EXTEND_ADDR1, INF?_PAN_ID, INF?_SHORT_ADDR"]
pub mod inf;
#[doc = "CHANNEL\n\nRead-write, reset value `0`. Fields: [`R`](channel::R), [`W`](channel::W)."]
pub type CHANNEL = crate::Reg<channel::CHANNEL_SPEC>;
#[doc = "CHANNEL"]
pub mod channel;
#[doc = "TX_POWER\n\nRead-write, reset value `0`. Fields: [`R`](tx_power::R), [`W`](tx_power::W)."]
pub type TX_POWER = crate::Reg<tx_power::TX_POWER_SPEC>;
#[doc = "TX_POWER"]
pub mod tx_power;
#[doc = "ED_SCAN_DURATION\n\nRead-write, reset value `0`. Fields: [`R`](ed_scan_duration::R), [`W`](ed_scan_duration::W)."]
pub type ED_SCAN_DURATION = crate::Reg<ed_scan_duration::ED_SCAN_DURATION_SPEC>;
#[doc = "ED_SCAN_DURATION"]
pub mod ed_scan_duration;
#[doc = "ED_SCAN_CFG\n\nRead-write, reset value `0`. Fields: [`R`](ed_scan_cfg::R), [`W`](ed_scan_cfg::W)."]
pub type ED_SCAN_CFG = crate::Reg<ed_scan_cfg::ED_SCAN_CFG_SPEC>;
#[doc = "ED_SCAN_CFG"]
pub mod ed_scan_cfg;
#[doc = "IFS\n\nRead-write, reset value `0`. Fields: [`R`](ifs::R), [`W`](ifs::W)."]
pub type IFS = crate::Reg<ifs::IFS_SPEC>;
#[doc = "IFS"]
pub mod ifs;
#[doc = "ACK_TIMEOUT\n\nRead-write, reset value `0`. Fields: [`R`](ack_timeout::R), [`W`](ack_timeout::W)."]
pub type ACK_TIMEOUT = crate::Reg<ack_timeout::ACK_TIMEOUT_SPEC>;
#[doc = "ACK_TIMEOUT"]
pub mod ack_timeout;
#[doc = "EVENT_EN\n\nRead-write, reset value `0`. Fields: [`R`](event_en::R), [`W`](event_en::W)."]
pub type EVENT_EN = crate::Reg<event_en::EVENT_EN_SPEC>;
#[doc = "EVENT_EN"]
pub mod event_en;
#[doc = "EVENT_STATUS\n\nRead-write, reset value `0`. Fields: [`R`](event_status::R), [`W`](event_status::W)."]
pub type EVENT_STATUS = crate::Reg<event_status::EVENT_STATUS_SPEC>;
#[doc = "EVENT_STATUS"]
pub mod event_status;
#[doc = "RX_ABORT_INTR_CTRL\n\nRead-write, reset value `0`. Fields: [`R`](rx_abort_intr_ctrl::R), [`W`](rx_abort_intr_ctrl::W)."]
pub type RX_ABORT_INTR_CTRL = crate::Reg<rx_abort_intr_ctrl::RX_ABORT_INTR_CTRL_SPEC>;
#[doc = "RX_ABORT_INTR_CTRL"]
pub mod rx_abort_intr_ctrl;
#[doc = "ACK_FRAME_PENDING_EN\n\nRead-write, reset value `0`. Fields: [`R`](ack_frame_pending_en::R), [`W`](ack_frame_pending_en::W)."]
pub type ACK_FRAME_PENDING_EN = crate::Reg<ack_frame_pending_en::ACK_FRAME_PENDING_EN_SPEC>;
#[doc = "ACK_FRAME_PENDING_EN"]
pub mod ack_frame_pending_en;
#[doc = "COEX_PTI\n\nRead-write, reset value `0`. Fields: [`R`](coex_pti::R), [`W`](coex_pti::W)."]
pub type COEX_PTI = crate::Reg<coex_pti::COEX_PTI_SPEC>;
#[doc = "COEX_PTI"]
pub mod coex_pti;
#[doc = "TX_ABORT_INTERRUPT_CONTROL\n\nRead-write, reset value `0`. Fields: [`R`](tx_abort_interrupt_control::R), [`W`](tx_abort_interrupt_control::W)."]
pub type TX_ABORT_INTERRUPT_CONTROL =
    crate::Reg<tx_abort_interrupt_control::TX_ABORT_INTERRUPT_CONTROL_SPEC>;
#[doc = "TX_ABORT_INTERRUPT_CONTROL"]
pub mod tx_abort_interrupt_control;
#[doc = "ENHANCE_ACK_CFG\n\nRead-write, reset value `0`. Fields: [`R`](enhance_ack_cfg::R), [`W`](enhance_ack_cfg::W)."]
pub type ENHANCE_ACK_CFG = crate::Reg<enhance_ack_cfg::ENHANCE_ACK_CFG_SPEC>;
#[doc = "ENHANCE_ACK_CFG"]
pub mod enhance_ack_cfg;
#[doc = "RX_STATUS\n\nRead-write, reset value `0`. Fields: [`R`](rx_status::R), [`W`](rx_status::W)."]
pub type RX_STATUS = crate::Reg<rx_status::RX_STATUS_SPEC>;
#[doc = "RX_STATUS"]
pub mod rx_status;
#[doc = "TX_STATUS\n\nRead-write, reset value `0`. Fields: [`R`](tx_status::R), [`W`](tx_status::W)."]
pub type TX_STATUS = crate::Reg<tx_status::TX_STATUS_SPEC>;
#[doc = "TX_STATUS"]
pub mod tx_status;
#[doc = "TXRX_STATUS\n\nRead-write, reset value `0`. Fields: [`R`](txrx_status::R), [`W`](txrx_status::W)."]
pub type TXRX_STATUS = crate::Reg<txrx_status::TXRX_STATUS_SPEC>;
#[doc = "TXRX_STATUS"]
pub mod txrx_status;
#[doc = "TX_CCM_SCHEDULE_STATUS\n\nRead-write, reset value `0`. Fields: [`R`](tx_ccm_schedule_status::R), [`W`](tx_ccm_schedule_status::W)."]
pub type TX_CCM_SCHEDULE_STATUS = crate::Reg<tx_ccm_schedule_status::TX_CCM_SCHEDULE_STATUS_SPEC>;
#[doc = "TX_CCM_SCHEDULE_STATUS"]
pub mod tx_ccm_schedule_status;
#[doc = "RX_LENGTH\n\nRead-write, reset value `0`. Fields: [`R`](rx_length::R), [`W`](rx_length::W)."]
pub type RX_LENGTH = crate::Reg<rx_length::RX_LENGTH_SPEC>;
#[doc = "RX_LENGTH"]
pub mod rx_length;
#[doc = "Cluster TIME%s, containing TIME?_THRESHOLD, TIME?_VALUE"]
pub use self::time::TIME;
#[doc = r"Cluster"]
#[doc = "Cluster TIME%s, containing TIME?_THRESHOLD, TIME?_VALUE"]
pub mod time;
#[doc = "CLK_COUNTER_MATCH_VAL\n\nRead-write, reset value `0`. Fields: [`R`](clk_counter_match_val::R), [`W`](clk_counter_match_val::W)."]
pub type CLK_COUNTER_MATCH_VAL = crate::Reg<clk_counter_match_val::CLK_COUNTER_MATCH_VAL_SPEC>;
#[doc = "CLK_COUNTER_MATCH_VAL"]
pub mod clk_counter_match_val;
#[doc = "CLK_COUNTER\n\nRead-write, reset value `0`. Fields: [`R`](clk_counter::R), [`W`](clk_counter::W)."]
pub type CLK_COUNTER = crate::Reg<clk_counter::CLK_COUNTER_SPEC>;
#[doc = "CLK_COUNTER"]
pub mod clk_counter;
#[doc = "IFS_COUNTER\n\nRead-write, reset value `0`. Fields: [`R`](ifs_counter::R), [`W`](ifs_counter::W)."]
pub type IFS_COUNTER = crate::Reg<ifs_counter::IFS_COUNTER_SPEC>;
#[doc = "IFS_COUNTER"]
pub mod ifs_counter;
#[doc = "SFD_WAIT_SYMBOL\n\nRead-write, reset value `0`. Fields: [`R`](sfd_wait_symbol::R), [`W`](sfd_wait_symbol::W)."]
pub type SFD_WAIT_SYMBOL = crate::Reg<sfd_wait_symbol::SFD_WAIT_SYMBOL_SPEC>;
#[doc = "SFD_WAIT_SYMBOL"]
pub mod sfd_wait_symbol;
#[doc = "TXRX_PATH_DELAY\n\nRead-write, reset value `0`. Fields: [`R`](txrx_path_delay::R), [`W`](txrx_path_delay::W)."]
pub type TXRX_PATH_DELAY = crate::Reg<txrx_path_delay::TXRX_PATH_DELAY_SPEC>;
#[doc = "TXRX_PATH_DELAY"]
pub mod txrx_path_delay;
#[doc = "BB_CLK\n\nRead-write, reset value `0`. Fields: [`R`](bb_clk::R), [`W`](bb_clk::W)."]
pub type BB_CLK = crate::Reg<bb_clk::BB_CLK_SPEC>;
#[doc = "BB_CLK"]
pub mod bb_clk;
#[doc = "TXDMA_ADDR\n\nRead-write, reset value `0`. Fields: [`R`](txdma_addr::R), [`W`](txdma_addr::W)."]
pub type TXDMA_ADDR = crate::Reg<txdma_addr::TXDMA_ADDR_SPEC>;
#[doc = "TXDMA_ADDR"]
pub mod txdma_addr;
#[doc = "TXDMA_CTRL_STATE\n\nRead-write, reset value `0`. Fields: [`R`](txdma_ctrl_state::R), [`W`](txdma_ctrl_state::W)."]
pub type TXDMA_CTRL_STATE = crate::Reg<txdma_ctrl_state::TXDMA_CTRL_STATE_SPEC>;
#[doc = "TXDMA_CTRL_STATE"]
pub mod txdma_ctrl_state;
#[doc = "TXDMA_ERR\n\nRead-write, reset value `0`. Fields: [`R`](txdma_err::R), [`W`](txdma_err::W)."]
pub type TXDMA_ERR = crate::Reg<txdma_err::TXDMA_ERR_SPEC>;
#[doc = "TXDMA_ERR"]
pub mod txdma_err;
#[doc = "RXDMA_ADDR\n\nRead-write, reset value `0`. Fields: [`R`](rxdma_addr::R), [`W`](rxdma_addr::W)."]
pub type RXDMA_ADDR = crate::Reg<rxdma_addr::RXDMA_ADDR_SPEC>;
#[doc = "RXDMA_ADDR"]
pub mod rxdma_addr;
#[doc = "RXDMA_CTRL_STATE\n\nRead-write, reset value `0`. Fields: [`R`](rxdma_ctrl_state::R), [`W`](rxdma_ctrl_state::W)."]
pub type RXDMA_CTRL_STATE = crate::Reg<rxdma_ctrl_state::RXDMA_CTRL_STATE_SPEC>;
#[doc = "RXDMA_CTRL_STATE"]
pub mod rxdma_ctrl_state;
#[doc = "RXDMA_ERR\n\nRead-write, reset value `0`. Fields: [`R`](rxdma_err::R), [`W`](rxdma_err::W)."]
pub type RXDMA_ERR = crate::Reg<rxdma_err::RXDMA_ERR_SPEC>;
#[doc = "RXDMA_ERR"]
pub mod rxdma_err;
#[doc = "DMA_GCK_CFG\n\nRead-write, reset value `0`. Fields: [`R`](dma_gck_cfg::R), [`W`](dma_gck_cfg::W)."]
pub type DMA_GCK_CFG = crate::Reg<dma_gck_cfg::DMA_GCK_CFG_SPEC>;
#[doc = "DMA_GCK_CFG"]
pub mod dma_gck_cfg;
#[doc = "DMA_DUMMY\n\nRead-write, reset value `0`. Fields: [`R`](dma_dummy::R), [`W`](dma_dummy::W)."]
pub type DMA_DUMMY = crate::Reg<dma_dummy::DMA_DUMMY_SPEC>;
#[doc = "DMA_DUMMY"]
pub mod dma_dummy;
#[doc = "PAON_DELAY\n\nRead-write, reset value `0`. Fields: [`R`](paon_delay::R), [`W`](paon_delay::W)."]
pub type PAON_DELAY = crate::Reg<paon_delay::PAON_DELAY_SPEC>;
#[doc = "PAON_DELAY"]
pub mod paon_delay;
#[doc = "TXON_DELAY\n\nRead-write, reset value `0`. Fields: [`R`](txon_delay::R), [`W`](txon_delay::W)."]
pub type TXON_DELAY = crate::Reg<txon_delay::TXON_DELAY_SPEC>;
#[doc = "TXON_DELAY"]
pub mod txon_delay;
#[doc = "TXEN_STOP_DELAY\n\nRead-write, reset value `0`. Fields: [`R`](txen_stop_delay::R), [`W`](txen_stop_delay::W)."]
pub type TXEN_STOP_DELAY = crate::Reg<txen_stop_delay::TXEN_STOP_DELAY_SPEC>;
#[doc = "TXEN_STOP_DELAY"]
pub mod txen_stop_delay;
#[doc = "TXOFF_DELAY\n\nRead-write, reset value `0`. Fields: [`R`](txoff_delay::R), [`W`](txoff_delay::W)."]
pub type TXOFF_DELAY = crate::Reg<txoff_delay::TXOFF_DELAY_SPEC>;
#[doc = "TXOFF_DELAY"]
pub mod txoff_delay;
#[doc = "RXON_DELAY\n\nRead-write, reset value `0`. Fields: [`R`](rxon_delay::R), [`W`](rxon_delay::W)."]
pub type RXON_DELAY = crate::Reg<rxon_delay::RXON_DELAY_SPEC>;
#[doc = "RXON_DELAY"]
pub mod rxon_delay;
#[doc = "TXRX_SWITCH_DELAY\n\nRead-write, reset value `0`. Fields: [`R`](txrx_switch_delay::R), [`W`](txrx_switch_delay::W)."]
pub type TXRX_SWITCH_DELAY = crate::Reg<txrx_switch_delay::TXRX_SWITCH_DELAY_SPEC>;
#[doc = "TXRX_SWITCH_DELAY"]
pub mod txrx_switch_delay;
#[doc = "CONT_RX_DELAY\n\nRead-write, reset value `0`. Fields: [`R`](cont_rx_delay::R), [`W`](cont_rx_delay::W)."]
pub type CONT_RX_DELAY = crate::Reg<cont_rx_delay::CONT_RX_DELAY_SPEC>;
#[doc = "CONT_RX_DELAY"]
pub mod cont_rx_delay;
#[doc = "DCDC_CTRL\n\nRead-write, reset value `0`. Fields: [`R`](dcdc_ctrl::R), [`W`](dcdc_ctrl::W)."]
pub type DCDC_CTRL = crate::Reg<dcdc_ctrl::DCDC_CTRL_SPEC>;
#[doc = "DCDC_CTRL"]
pub mod dcdc_ctrl;
#[doc = "DEBUG_CTRL\n\nRead-write, reset value `0`. Fields: [`R`](debug_ctrl::R), [`W`](debug_ctrl::W)."]
pub type DEBUG_CTRL = crate::Reg<debug_ctrl::DEBUG_CTRL_SPEC>;
#[doc = "DEBUG_CTRL"]
pub mod debug_ctrl;
#[doc = "SEC_CTRL\n\nRead-write, reset value `0`. Fields: [`R`](sec_ctrl::R), [`W`](sec_ctrl::W)."]
pub type SEC_CTRL = crate::Reg<sec_ctrl::SEC_CTRL_SPEC>;
#[doc = "SEC_CTRL"]
pub mod sec_ctrl;
#[doc = "SEC_EXTEND_ADDRESS0\n\nRead-write, reset value `0`. Fields: [`R`](sec_extend_address0::R), [`W`](sec_extend_address0::W)."]
pub type SEC_EXTEND_ADDRESS0 = crate::Reg<sec_extend_address0::SEC_EXTEND_ADDRESS0_SPEC>;
#[doc = "SEC_EXTEND_ADDRESS0"]
pub mod sec_extend_address0;
#[doc = "SEC_EXTEND_ADDRESS1\n\nRead-write, reset value `0`. Fields: [`R`](sec_extend_address1::R), [`W`](sec_extend_address1::W)."]
pub type SEC_EXTEND_ADDRESS1 = crate::Reg<sec_extend_address1::SEC_EXTEND_ADDRESS1_SPEC>;
#[doc = "SEC_EXTEND_ADDRESS1"]
pub mod sec_extend_address1;
#[doc = "SEC_KEY%s\n\nRead-write, reset value `0`. Fields: [`R`](sec_key::R), [`W`](sec_key::W)."]
pub type SEC_KEY = crate::Reg<sec_key::SEC_KEY_SPEC>;
#[doc = "SEC_KEY%s"]
pub mod sec_key;
#[doc = "SFD_TIMEOUT_CNT\n\nRead-write, reset value `0`. Fields: [`R`](sfd_timeout_cnt::R), [`W`](sfd_timeout_cnt::W)."]
pub type SFD_TIMEOUT_CNT = crate::Reg<sfd_timeout_cnt::SFD_TIMEOUT_CNT_SPEC>;
#[doc = "SFD_TIMEOUT_CNT"]
pub mod sfd_timeout_cnt;
#[doc = "CRC_ERROR_CNT\n\nRead-write, reset value `0`. Fields: [`R`](crc_error_cnt::R), [`W`](crc_error_cnt::W)."]
pub type CRC_ERROR_CNT = crate::Reg<crc_error_cnt::CRC_ERROR_CNT_SPEC>;
#[doc = "CRC_ERROR_CNT"]
pub mod crc_error_cnt;
#[doc = "ED_ABORT_CNT\n\nRead-write, reset value `0`. Fields: [`R`](ed_abort_cnt::R), [`W`](ed_abort_cnt::W)."]
pub type ED_ABORT_CNT = crate::Reg<ed_abort_cnt::ED_ABORT_CNT_SPEC>;
#[doc = "ED_ABORT_CNT"]
pub mod ed_abort_cnt;
#[doc = "CCA_FAIL_CNT\n\nRead-write, reset value `0`. Fields: [`R`](cca_fail_cnt::R), [`W`](cca_fail_cnt::W)."]
pub type CCA_FAIL_CNT = crate::Reg<cca_fail_cnt::CCA_FAIL_CNT_SPEC>;
#[doc = "CCA_FAIL_CNT"]
pub mod cca_fail_cnt;
#[doc = "RX_FILTER_FAIL_CNT\n\nRead-write, reset value `0`. Fields: [`R`](rx_filter_fail_cnt::R), [`W`](rx_filter_fail_cnt::W)."]
pub type RX_FILTER_FAIL_CNT = crate::Reg<rx_filter_fail_cnt::RX_FILTER_FAIL_CNT_SPEC>;
#[doc = "RX_FILTER_FAIL_CNT"]
pub mod rx_filter_fail_cnt;
#[doc = "NO_RSS_DETECT_CNT\n\nRead-write, reset value `0`. Fields: [`R`](no_rss_detect_cnt::R), [`W`](no_rss_detect_cnt::W)."]
pub type NO_RSS_DETECT_CNT = crate::Reg<no_rss_detect_cnt::NO_RSS_DETECT_CNT_SPEC>;
#[doc = "NO_RSS_DETECT_CNT"]
pub mod no_rss_detect_cnt;
#[doc = "RX_ABORT_COEX_CNT\n\nRead-write, reset value `0`. Fields: [`R`](rx_abort_coex_cnt::R), [`W`](rx_abort_coex_cnt::W)."]
pub type RX_ABORT_COEX_CNT = crate::Reg<rx_abort_coex_cnt::RX_ABORT_COEX_CNT_SPEC>;
#[doc = "RX_ABORT_COEX_CNT"]
pub mod rx_abort_coex_cnt;
#[doc = "RX_RESTART_CNT\n\nRead-write, reset value `0`. Fields: [`R`](rx_restart_cnt::R), [`W`](rx_restart_cnt::W)."]
pub type RX_RESTART_CNT = crate::Reg<rx_restart_cnt::RX_RESTART_CNT_SPEC>;
#[doc = "RX_RESTART_CNT"]
pub mod rx_restart_cnt;
#[doc = "TX_ACK_ABORT_COEX_CNT\n\nRead-write, reset value `0`. Fields: [`R`](tx_ack_abort_coex_cnt::R), [`W`](tx_ack_abort_coex_cnt::W)."]
pub type TX_ACK_ABORT_COEX_CNT = crate::Reg<tx_ack_abort_coex_cnt::TX_ACK_ABORT_COEX_CNT_SPEC>;
#[doc = "TX_ACK_ABORT_COEX_CNT"]
pub mod tx_ack_abort_coex_cnt;
#[doc = "ED_SCAN_COEX_CNT\n\nRead-write, reset value `0`. Fields: [`R`](ed_scan_coex_cnt::R), [`W`](ed_scan_coex_cnt::W)."]
pub type ED_SCAN_COEX_CNT = crate::Reg<ed_scan_coex_cnt::ED_SCAN_COEX_CNT_SPEC>;
#[doc = "ED_SCAN_COEX_CNT"]
pub mod ed_scan_coex_cnt;
#[doc = "RX_ACK_ABORT_COEX_CNT\n\nRead-write, reset value `0`. Fields: [`R`](rx_ack_abort_coex_cnt::R), [`W`](rx_ack_abort_coex_cnt::W)."]
pub type RX_ACK_ABORT_COEX_CNT = crate::Reg<rx_ack_abort_coex_cnt::RX_ACK_ABORT_COEX_CNT_SPEC>;
#[doc = "RX_ACK_ABORT_COEX_CNT"]
pub mod rx_ack_abort_coex_cnt;
#[doc = "RX_ACK_TIMEOUT_CNT\n\nRead-write, reset value `0`. Fields: [`R`](rx_ack_timeout_cnt::R), [`W`](rx_ack_timeout_cnt::W)."]
pub type RX_ACK_TIMEOUT_CNT = crate::Reg<rx_ack_timeout_cnt::RX_ACK_TIMEOUT_CNT_SPEC>;
#[doc = "RX_ACK_TIMEOUT_CNT"]
pub mod rx_ack_timeout_cnt;
#[doc = "TX_BREAK_COEX_CNT\n\nRead-write, reset value `0`. Fields: [`R`](tx_break_coex_cnt::R), [`W`](tx_break_coex_cnt::W)."]
pub type TX_BREAK_COEX_CNT = crate::Reg<tx_break_coex_cnt::TX_BREAK_COEX_CNT_SPEC>;
#[doc = "TX_BREAK_COEX_CNT"]
pub mod tx_break_coex_cnt;
#[doc = "TX_SECURITY_ERROR_CNT\n\nRead-write, reset value `0`. Fields: [`R`](tx_security_error_cnt::R), [`W`](tx_security_error_cnt::W)."]
pub type TX_SECURITY_ERROR_CNT = crate::Reg<tx_security_error_cnt::TX_SECURITY_ERROR_CNT_SPEC>;
#[doc = "TX_SECURITY_ERROR_CNT"]
pub mod tx_security_error_cnt;
#[doc = "CCA_BUSY_CNT\n\nRead-write, reset value `0`. Fields: [`R`](cca_busy_cnt::R), [`W`](cca_busy_cnt::W)."]
pub type CCA_BUSY_CNT = crate::Reg<cca_busy_cnt::CCA_BUSY_CNT_SPEC>;
#[doc = "CCA_BUSY_CNT"]
pub mod cca_busy_cnt;
#[doc = "ERROR_CNT_CLEAR\n\nRead-write, reset value `0`. Fields: [`R`](error_cnt_clear::R), [`W`](error_cnt_clear::W)."]
pub type ERROR_CNT_CLEAR = crate::Reg<error_cnt_clear::ERROR_CNT_CLEAR_SPEC>;
#[doc = "ERROR_CNT_CLEAR"]
pub mod error_cnt_clear;
#[doc = "DEBUG_SEL_CFG0\n\nRead-write, reset value `0`. Fields: [`R`](debug_sel_cfg0::R), [`W`](debug_sel_cfg0::W)."]
pub type DEBUG_SEL_CFG0 = crate::Reg<debug_sel_cfg0::DEBUG_SEL_CFG0_SPEC>;
#[doc = "DEBUG_SEL_CFG0"]
pub mod debug_sel_cfg0;
#[doc = "DEBUG_SEL_CFG1\n\nRead-write, reset value `0`. Fields: [`R`](debug_sel_cfg1::R), [`W`](debug_sel_cfg1::W)."]
pub type DEBUG_SEL_CFG1 = crate::Reg<debug_sel_cfg1::DEBUG_SEL_CFG1_SPEC>;
#[doc = "DEBUG_SEL_CFG1"]
pub mod debug_sel_cfg1;
#[doc = "RX_TIMEOUT_TARGET_CNT\n\nRead-write, reset value `0`. Fields: [`R`](rx_timeout_target_cnt::R), [`W`](rx_timeout_target_cnt::W)."]
pub type RX_TIMEOUT_TARGET_CNT = crate::Reg<rx_timeout_target_cnt::RX_TIMEOUT_TARGET_CNT_SPEC>;
#[doc = "RX_TIMEOUT_TARGET_CNT"]
pub mod rx_timeout_target_cnt;
#[doc = "MODSLP_CONFIG\n\nRead-write, reset value `0`. Fields: [`R`](modslp_config::R), [`W`](modslp_config::W)."]
pub type MODSLP_CONFIG = crate::Reg<modslp_config::MODSLP_CONFIG_SPEC>;
#[doc = "MODSLP_CONFIG"]
pub mod modslp_config;
#[doc = "MODSLP_STATUS\n\nRead-write, reset value `0`. Fields: [`R`](modslp_status::R), [`W`](modslp_status::W)."]
pub type MODSLP_STATUS = crate::Reg<modslp_status::MODSLP_STATUS_SPEC>;
#[doc = "MODSLP_STATUS"]
pub mod modslp_status;
#[doc = "MODSLP_WW\n\nRead-write, reset value `0`. Fields: [`R`](modslp_ww::R), [`W`](modslp_ww::W)."]
pub type MODSLP_WW = crate::Reg<modslp_ww::MODSLP_WW_SPEC>;
#[doc = "MODSLP_WW"]
pub mod modslp_ww;
#[doc = "MODSLP_INTR_WAKE_CONFIG\n\nRead-write, reset value `0`. Fields: [`R`](modslp_intr_wake_config::R), [`W`](modslp_intr_wake_config::W)."]
pub type MODSLP_INTR_WAKE_CONFIG =
    crate::Reg<modslp_intr_wake_config::MODSLP_INTR_WAKE_CONFIG_SPEC>;
#[doc = "MODSLP_INTR_WAKE_CONFIG"]
pub mod modslp_intr_wake_config;
#[doc = "MAC_DATE\n\nRead-write, reset value `0`. Fields: [`R`](mac_date::R), [`W`](mac_date::W)."]
pub type MAC_DATE = crate::Reg<mac_date::MAC_DATE_SPEC>;
#[doc = "MAC_DATE"]
pub mod mac_date;
