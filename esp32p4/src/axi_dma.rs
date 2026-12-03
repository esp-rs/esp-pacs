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
    #[doc = "0x00..0x138 - Cluster IN_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?, IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK1_CH?, IN_LINK2_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, IN_CRC_INIT_DATA_CH?, RX_CRC_WIDTH_CH?, IN_CRC_CLEAR_CH?, IN_CRC_FINAL_RESULT_CH?, RX_CRC_EN_WR_DATA_CH?, RX_CRC_EN_ADDR_CH?, RX_CRC_DATA_EN_WR_DATA_CH?, RX_CRC_DATA_EN_ADDR_CH?"]
    #[inline(always)]
    pub const fn in_ch(self, n: usize) -> IN_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_CH>::from_ptr(self.ptr.wrapping_add(0 + n * 104).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x138 - Cluster IN_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?, IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK1_CH?, IN_LINK2_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, IN_CRC_INIT_DATA_CH?, RX_CRC_WIDTH_CH?, IN_CRC_CLEAR_CH?, IN_CRC_FINAL_RESULT_CH?, RX_CRC_EN_WR_DATA_CH?, RX_CRC_EN_ADDR_CH?, RX_CRC_DATA_EN_WR_DATA_CH?, RX_CRC_DATA_EN_ADDR_CH?"]
    #[inline(always)]
    pub fn in_ch_iter(self) -> crate::ArrayIter<IN_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 104, 3) }
    }
    #[doc = "0x138..0x270 - Cluster OUT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK1_CH?, OUT_LINK2_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?, OUT_CRC_INIT_DATA_CH?, TX_CRC_WIDTH_CH?, OUT_CRC_CLEAR_CH?, OUT_CRC_FINAL_RESULT_CH?, TX_CRC_EN_WR_DATA_CH?, TX_CRC_EN_ADDR_CH?, TX_CRC_DATA_EN_WR_DATA_CH?, TX_CRC_DATA_EN_ADDR_CH?"]
    #[inline(always)]
    pub const fn out_ch(self, n: usize) -> OUT_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OUT_CH>::from_ptr(self.ptr.wrapping_add(312 + n * 104).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x138..0x270 - Cluster OUT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK1_CH?, OUT_LINK2_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?, OUT_CRC_INIT_DATA_CH?, TX_CRC_WIDTH_CH?, OUT_CRC_CLEAR_CH?, OUT_CRC_FINAL_RESULT_CH?, TX_CRC_EN_WR_DATA_CH?, TX_CRC_EN_ADDR_CH?, TX_CRC_DATA_EN_WR_DATA_CH?, TX_CRC_DATA_EN_ADDR_CH?"]
    #[inline(always)]
    pub fn out_ch_iter(self) -> crate::ArrayIter<OUT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(312), 104, 3) }
    }
    #[doc = "0x270 - This retister is used to config arbiter time slice"]
    #[inline(always)]
    pub const fn arb_timeout(self) -> ARB_TIMEOUT {
        unsafe { <ARB_TIMEOUT>::from_ptr(self.ptr.wrapping_add(624).cast()) }
    }
    #[doc = "0x274 - This register is used to config arbiter weight function to on or off"]
    #[inline(always)]
    pub const fn weight_en(self) -> WEIGHT_EN {
        unsafe { <WEIGHT_EN>::from_ptr(self.ptr.wrapping_add(628).cast()) }
    }
    #[doc = "0x278 - Mem power configure register of Rx channel"]
    #[inline(always)]
    pub const fn in_mem_conf(self) -> IN_MEM_CONF {
        unsafe { <IN_MEM_CONF>::from_ptr(self.ptr.wrapping_add(632).cast()) }
    }
    #[doc = "0x27c - The start address of accessible address space."]
    #[inline(always)]
    pub const fn intr_mem_start_addr(self) -> INTR_MEM_START_ADDR {
        unsafe { <INTR_MEM_START_ADDR>::from_ptr(self.ptr.wrapping_add(636).cast()) }
    }
    #[doc = "0x280 - The end address of accessible address space. The access address beyond this range would lead to descriptor error."]
    #[inline(always)]
    pub const fn intr_mem_end_addr(self) -> INTR_MEM_END_ADDR {
        unsafe { <INTR_MEM_END_ADDR>::from_ptr(self.ptr.wrapping_add(640).cast()) }
    }
    #[doc = "0x284 - The start address of accessible address space."]
    #[inline(always)]
    pub const fn extr_mem_start_addr(self) -> EXTR_MEM_START_ADDR {
        unsafe { <EXTR_MEM_START_ADDR>::from_ptr(self.ptr.wrapping_add(644).cast()) }
    }
    #[doc = "0x288 - The end address of accessible address space. The access address beyond this range would lead to descriptor error."]
    #[inline(always)]
    pub const fn extr_mem_end_addr(self) -> EXTR_MEM_END_ADDR {
        unsafe { <EXTR_MEM_END_ADDR>::from_ptr(self.ptr.wrapping_add(648).cast()) }
    }
    #[doc = "0x28c..0x298 - The rx channel %s reset valid_flag register."]
    #[inline(always)]
    pub const fn in_reset_avail_ch(self, n: usize) -> IN_RESET_AVAIL_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_RESET_AVAIL_CH>::from_ptr(self.ptr.wrapping_add(652 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x28c..0x298 - The rx channel %s reset valid_flag register."]
    #[inline(always)]
    pub fn in_reset_avail_ch_iter(self) -> crate::ArrayIter<IN_RESET_AVAIL_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(652), 4, 3) }
    }
    #[doc = "0x298..0x2a4 - The tx channel %s reset valid_flag register."]
    #[inline(always)]
    pub const fn out_reset_avail_ch(self, n: usize) -> OUT_RESET_AVAIL_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OUT_RESET_AVAIL_CH>::from_ptr(self.ptr.wrapping_add(664 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x298..0x2a4 - The tx channel %s reset valid_flag register."]
    #[inline(always)]
    pub fn out_reset_avail_ch_iter(self) -> crate::ArrayIter<OUT_RESET_AVAIL_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(664), 4, 3) }
    }
    #[doc = "0x2a8 - MISC register"]
    #[inline(always)]
    pub const fn misc_conf(self) -> MISC_CONF {
        unsafe { <MISC_CONF>::from_ptr(self.ptr.wrapping_add(680).cast()) }
    }
    #[doc = "0x2ac - reserved"]
    #[inline(always)]
    pub const fn rdn_result(self) -> RDN_RESULT {
        unsafe { <RDN_RESULT>::from_ptr(self.ptr.wrapping_add(684).cast()) }
    }
    #[doc = "0x2b0 - reserved"]
    #[inline(always)]
    pub const fn rdn_eco_high(self) -> RDN_ECO_HIGH {
        unsafe { <RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(688).cast()) }
    }
    #[doc = "0x2b4 - reserved"]
    #[inline(always)]
    pub const fn rdn_eco_low(self) -> RDN_ECO_LOW {
        unsafe { <RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(692).cast()) }
    }
    #[doc = "0x2b8 - AXI wr responce cnt register."]
    #[inline(always)]
    pub const fn wresp_cnt(self) -> WRESP_CNT {
        unsafe { <WRESP_CNT>::from_ptr(self.ptr.wrapping_add(696).cast()) }
    }
    #[doc = "0x2bc - AXI wr responce cnt register."]
    #[inline(always)]
    pub const fn rresp_cnt(self) -> RRESP_CNT {
        unsafe { <RRESP_CNT>::from_ptr(self.ptr.wrapping_add(700).cast()) }
    }
    #[doc = "0x2c0 - Receive FIFO status of Rx channel 0"]
    #[inline(always)]
    pub const fn infifo_status1_ch0(self) -> INFIFO_STATUS1_CH0 {
        unsafe { <INFIFO_STATUS1_CH0>::from_ptr(self.ptr.wrapping_add(704).cast()) }
    }
    #[doc = "0x2c4 - Receive FIFO status of Rx channel 1"]
    #[inline(always)]
    pub const fn infifo_status1_ch1(self) -> INFIFO_STATUS1_CH1 {
        unsafe { <INFIFO_STATUS1_CH1>::from_ptr(self.ptr.wrapping_add(708).cast()) }
    }
    #[doc = "0x2c8 - Receive FIFO status of Rx channel 1"]
    #[inline(always)]
    pub const fn infifo_status1_ch2(self) -> INFIFO_STATUS1_CH2 {
        unsafe { <INFIFO_STATUS1_CH2>::from_ptr(self.ptr.wrapping_add(712).cast()) }
    }
    #[doc = "0x2cc - Receive FIFO status of Tx channel 0"]
    #[inline(always)]
    pub const fn outfifo_status1_ch0(self) -> OUTFIFO_STATUS1_CH0 {
        unsafe { <OUTFIFO_STATUS1_CH0>::from_ptr(self.ptr.wrapping_add(716).cast()) }
    }
    #[doc = "0x2d0 - Receive FIFO status of Tx channel 1"]
    #[inline(always)]
    pub const fn outfifo_status1_ch1(self) -> OUTFIFO_STATUS1_CH1 {
        unsafe { <OUTFIFO_STATUS1_CH1>::from_ptr(self.ptr.wrapping_add(720).cast()) }
    }
    #[doc = "0x2d4 - Receive FIFO status of Tx channel 1"]
    #[inline(always)]
    pub const fn outfifo_status1_ch2(self) -> OUTFIFO_STATUS1_CH2 {
        unsafe { <OUTFIFO_STATUS1_CH2>::from_ptr(self.ptr.wrapping_add(724).cast()) }
    }
    #[doc = "0x2d8 - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(728).cast()) }
    }
    #[doc = "0x2dc - Version control register"]
    #[inline(always)]
    pub const fn link_switch_state(self) -> LINK_SWITCH_STATE {
        unsafe { <LINK_SWITCH_STATE>::from_ptr(self.ptr.wrapping_add(732).cast()) }
    }
}
#[doc = "Cluster IN_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?, IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK1_CH?, IN_LINK2_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, IN_CRC_INIT_DATA_CH?, RX_CRC_WIDTH_CH?, IN_CRC_CLEAR_CH?, IN_CRC_FINAL_RESULT_CH?, RX_CRC_EN_WR_DATA_CH?, RX_CRC_EN_ADDR_CH?, RX_CRC_DATA_EN_WR_DATA_CH?, RX_CRC_DATA_EN_ADDR_CH?"]
pub use self::in_ch::IN_CH;
#[doc = r"Cluster"]
#[doc = "Cluster IN_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?, IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK1_CH?, IN_LINK2_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, IN_CRC_INIT_DATA_CH?, RX_CRC_WIDTH_CH?, IN_CRC_CLEAR_CH?, IN_CRC_FINAL_RESULT_CH?, RX_CRC_EN_WR_DATA_CH?, RX_CRC_EN_ADDR_CH?, RX_CRC_DATA_EN_WR_DATA_CH?, RX_CRC_DATA_EN_ADDR_CH?"]
pub mod in_ch;
#[doc = "Cluster OUT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK1_CH?, OUT_LINK2_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?, OUT_CRC_INIT_DATA_CH?, TX_CRC_WIDTH_CH?, OUT_CRC_CLEAR_CH?, OUT_CRC_FINAL_RESULT_CH?, TX_CRC_EN_WR_DATA_CH?, TX_CRC_EN_ADDR_CH?, TX_CRC_DATA_EN_WR_DATA_CH?, TX_CRC_DATA_EN_ADDR_CH?"]
pub use self::out_ch::OUT_CH;
#[doc = r"Cluster"]
#[doc = "Cluster OUT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK1_CH?, OUT_LINK2_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?, OUT_CRC_INIT_DATA_CH?, TX_CRC_WIDTH_CH?, OUT_CRC_CLEAR_CH?, OUT_CRC_FINAL_RESULT_CH?, TX_CRC_EN_WR_DATA_CH?, TX_CRC_EN_ADDR_CH?, TX_CRC_DATA_EN_WR_DATA_CH?, TX_CRC_DATA_EN_ADDR_CH?"]
pub mod out_ch;
#[doc = "This retister is used to config arbiter time slice\n\nRead-write, reset value `0`. Fields: [`R`](arb_timeout::R), [`W`](arb_timeout::W)."]
pub type ARB_TIMEOUT = crate::Reg<arb_timeout::ARB_TIMEOUT_SPEC>;
#[doc = "This retister is used to config arbiter time slice"]
pub mod arb_timeout;
#[doc = "This register is used to config arbiter weight function to on or off\n\nRead-write, reset value `0`. Fields: [`R`](weight_en::R), [`W`](weight_en::W)."]
pub type WEIGHT_EN = crate::Reg<weight_en::WEIGHT_EN_SPEC>;
#[doc = "This register is used to config arbiter weight function to on or off"]
pub mod weight_en;
#[doc = "Mem power configure register of Rx channel\n\nRead-write, reset value `0`. Fields: [`R`](in_mem_conf::R), [`W`](in_mem_conf::W)."]
pub type IN_MEM_CONF = crate::Reg<in_mem_conf::IN_MEM_CONF_SPEC>;
#[doc = "Mem power configure register of Rx channel"]
pub mod in_mem_conf;
#[doc = "The start address of accessible address space.\n\nRead-write, reset value `0x3010_0000`. Fields: [`R`](intr_mem_start_addr::R), [`W`](intr_mem_start_addr::W)."]
pub type INTR_MEM_START_ADDR = crate::Reg<intr_mem_start_addr::INTR_MEM_START_ADDR_SPEC>;
#[doc = "The start address of accessible address space."]
pub mod intr_mem_start_addr;
#[doc = "The end address of accessible address space. The access address beyond this range would lead to descriptor error.\n\nRead-write, reset value `0x8fff_ffff`. Fields: [`R`](intr_mem_end_addr::R), [`W`](intr_mem_end_addr::W)."]
pub type INTR_MEM_END_ADDR = crate::Reg<intr_mem_end_addr::INTR_MEM_END_ADDR_SPEC>;
#[doc = "The end address of accessible address space. The access address beyond this range would lead to descriptor error."]
pub mod intr_mem_end_addr;
#[doc = "The start address of accessible address space.\n\nRead-write, reset value `0x3010_0000`. Fields: [`R`](extr_mem_start_addr::R), [`W`](extr_mem_start_addr::W)."]
pub type EXTR_MEM_START_ADDR = crate::Reg<extr_mem_start_addr::EXTR_MEM_START_ADDR_SPEC>;
#[doc = "The start address of accessible address space."]
pub mod extr_mem_start_addr;
#[doc = "The end address of accessible address space. The access address beyond this range would lead to descriptor error.\n\nRead-write, reset value `0x8fff_ffff`. Fields: [`R`](extr_mem_end_addr::R), [`W`](extr_mem_end_addr::W)."]
pub type EXTR_MEM_END_ADDR = crate::Reg<extr_mem_end_addr::EXTR_MEM_END_ADDR_SPEC>;
#[doc = "The end address of accessible address space. The access address beyond this range would lead to descriptor error."]
pub mod extr_mem_end_addr;
#[doc = "The rx channel %s reset valid_flag register.\n\nRead-only, reset value `0x01`. Fields: [`R`](in_reset_avail_ch::R)."]
pub type IN_RESET_AVAIL_CH = crate::Reg<in_reset_avail_ch::IN_RESET_AVAIL_CH_SPEC>;
#[doc = "The rx channel %s reset valid_flag register."]
pub mod in_reset_avail_ch;
#[doc = "The tx channel %s reset valid_flag register.\n\nRead-only, reset value `0x01`. Fields: [`R`](out_reset_avail_ch::R)."]
pub type OUT_RESET_AVAIL_CH = crate::Reg<out_reset_avail_ch::OUT_RESET_AVAIL_CH_SPEC>;
#[doc = "The tx channel %s reset valid_flag register."]
pub mod out_reset_avail_ch;
#[doc = "MISC register\n\nRead-write, reset value `0`. Fields: [`R`](misc_conf::R), [`W`](misc_conf::W)."]
pub type MISC_CONF = crate::Reg<misc_conf::MISC_CONF_SPEC>;
#[doc = "MISC register"]
pub mod misc_conf;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](rdn_result::R), [`W`](rdn_result::W)."]
pub type RDN_RESULT = crate::Reg<rdn_result::RDN_RESULT_SPEC>;
#[doc = "reserved"]
pub mod rdn_result;
#[doc = "reserved\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](rdn_eco_high::R), [`W`](rdn_eco_high::W)."]
pub type RDN_ECO_HIGH = crate::Reg<rdn_eco_high::RDN_ECO_HIGH_SPEC>;
#[doc = "reserved"]
pub mod rdn_eco_high;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](rdn_eco_low::R), [`W`](rdn_eco_low::W)."]
pub type RDN_ECO_LOW = crate::Reg<rdn_eco_low::RDN_ECO_LOW_SPEC>;
#[doc = "reserved"]
pub mod rdn_eco_low;
#[doc = "AXI wr responce cnt register.\n\nRead-only, reset value `0`. Fields: [`R`](wresp_cnt::R)."]
pub type WRESP_CNT = crate::Reg<wresp_cnt::WRESP_CNT_SPEC>;
#[doc = "AXI wr responce cnt register."]
pub mod wresp_cnt;
#[doc = "AXI wr responce cnt register.\n\nRead-only, reset value `0`. Fields: [`R`](rresp_cnt::R)."]
pub type RRESP_CNT = crate::Reg<rresp_cnt::RRESP_CNT_SPEC>;
#[doc = "AXI wr responce cnt register."]
pub mod rresp_cnt;
#[doc = "Receive FIFO status of Rx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](infifo_status1_ch0::R)."]
pub type INFIFO_STATUS1_CH0 = crate::Reg<infifo_status1_ch0::INFIFO_STATUS1_CH0_SPEC>;
#[doc = "Receive FIFO status of Rx channel 0"]
pub mod infifo_status1_ch0;
#[doc = "Receive FIFO status of Rx channel 1\n\nRead-only, reset value `0`. Fields: [`R`](infifo_status1_ch1::R)."]
pub type INFIFO_STATUS1_CH1 = crate::Reg<infifo_status1_ch1::INFIFO_STATUS1_CH1_SPEC>;
#[doc = "Receive FIFO status of Rx channel 1"]
pub mod infifo_status1_ch1;
#[doc = "Receive FIFO status of Rx channel 1\n\nRead-only, reset value `0`. Fields: [`R`](infifo_status1_ch2::R)."]
pub type INFIFO_STATUS1_CH2 = crate::Reg<infifo_status1_ch2::INFIFO_STATUS1_CH2_SPEC>;
#[doc = "Receive FIFO status of Rx channel 1"]
pub mod infifo_status1_ch2;
#[doc = "Receive FIFO status of Tx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](outfifo_status1_ch0::R)."]
pub type OUTFIFO_STATUS1_CH0 = crate::Reg<outfifo_status1_ch0::OUTFIFO_STATUS1_CH0_SPEC>;
#[doc = "Receive FIFO status of Tx channel 0"]
pub mod outfifo_status1_ch0;
#[doc = "Receive FIFO status of Tx channel 1\n\nRead-only, reset value `0`. Fields: [`R`](outfifo_status1_ch1::R)."]
pub type OUTFIFO_STATUS1_CH1 = crate::Reg<outfifo_status1_ch1::OUTFIFO_STATUS1_CH1_SPEC>;
#[doc = "Receive FIFO status of Tx channel 1"]
pub mod outfifo_status1_ch1;
#[doc = "Receive FIFO status of Tx channel 1\n\nRead-only, reset value `0`. Fields: [`R`](outfifo_status1_ch2::R)."]
pub type OUTFIFO_STATUS1_CH2 = crate::Reg<outfifo_status1_ch2::OUTFIFO_STATUS1_CH2_SPEC>;
#[doc = "Receive FIFO status of Tx channel 1"]
pub mod outfifo_status1_ch2;
#[doc = "Version control register\n\nRead-write, reset value `0x0230_3140`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
#[doc = "Version control register\n\nRead-write, reset value `0`. Fields: [`R`](link_switch_state::R), [`W`](link_switch_state::W)."]
pub type LINK_SWITCH_STATE = crate::Reg<link_switch_state::LINK_SWITCH_STATE_SPEC>;
#[doc = "Version control register"]
pub mod link_switch_state;
