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
    #[doc = "0x00..0x500 - Cluster OUT_CH%s, containing OUT_CONF0_CH?, OUT_INT_RAW_CH?, OUT_INT_ENA_CH?, OUT_INT_ST_CH?, OUT_INT_CLR_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CONF_CH?, OUT_LINK_ADDR_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_ARB_CH?, OUT_RO_STATUS_CH?, OUT_RO_PD_CONF_CH?, OUT_MODE_ENABLE_CH?, OUT_MODE_YUV_CH?, OUT_ETM_CONF_CH?, OUT_BUF_LEN_CH?, OUT_FIFO_BCNT_CH?, OUT_PUSH_BYTECNT_CH?, OUT_XADDR_CH?, OUT_BLOCK_BUF_LEN_CH?"]
    #[inline(always)]
    pub const fn out_ch(self, n: usize) -> OUT_CH {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <OUT_CH>::from_ptr(self.ptr.wrapping_add(0 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x500 - Cluster OUT_CH%s, containing OUT_CONF0_CH?, OUT_INT_RAW_CH?, OUT_INT_ENA_CH?, OUT_INT_ST_CH?, OUT_INT_CLR_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CONF_CH?, OUT_LINK_ADDR_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_ARB_CH?, OUT_RO_STATUS_CH?, OUT_RO_PD_CONF_CH?, OUT_MODE_ENABLE_CH?, OUT_MODE_YUV_CH?, OUT_ETM_CONF_CH?, OUT_BUF_LEN_CH?, OUT_FIFO_BCNT_CH?, OUT_PUSH_BYTECNT_CH?, OUT_XADDR_CH?, OUT_BLOCK_BUF_LEN_CH?"]
    #[inline(always)]
    pub fn out_ch_iter(self) -> crate::ArrayIter<OUT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 256, 5) }
    }
    #[doc = "0x500..0xa00 - Cluster IN_CH%s, containing IN_CONF0_CH\\[0-4\\], IN_INT_RAW_CH\\[0-4\\], IN_INT_ENA_CH\\[0-4\\], IN_INT_ST_CH\\[0-4\\], IN_INT_CLR_CH\\[0-4\\], INFIFO_STATUS_CH\\[0-4\\], IN_POP_CH\\[0-4\\], IN_LINK_CONF_CH\\[0-4\\], IN_LINK_ADDR_CH\\[0-4\\], IN_STATE_CH\\[0-4\\], IN_SUC_EOF_DES_ADDR_CH\\[0-4\\], IN_ERR_EOF_DES_ADDR_CH\\[0-4\\], IN_DSCR_CH\\[0-4\\], IN_DSCR_BF0_CH\\[0-4\\], IN_DSCR_BF1_CH\\[0-4\\], IN_ARB_CH\\[0-4\\], IN_RO_PD_CONF_CH\\[0-4\\], IN_ETM_CONF_CH\\[0-4\\], IN_FIFO_CNT_CH\\[0-4\\], IN_POP_DATA_CNT_CH\\[0-4\\], IN_XADDR_CH\\[0-4\\], IN_BUF_HB_RCV_CH\\[0-4\\]"]
    #[inline(always)]
    pub const fn in_ch(self, n: usize) -> IN_CH {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <IN_CH>::from_ptr(self.ptr.wrapping_add(1280 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x500..0xa00 - Cluster IN_CH%s, containing IN_CONF0_CH\\[0-4\\], IN_INT_RAW_CH\\[0-4\\], IN_INT_ENA_CH\\[0-4\\], IN_INT_ST_CH\\[0-4\\], IN_INT_CLR_CH\\[0-4\\], INFIFO_STATUS_CH\\[0-4\\], IN_POP_CH\\[0-4\\], IN_LINK_CONF_CH\\[0-4\\], IN_LINK_ADDR_CH\\[0-4\\], IN_STATE_CH\\[0-4\\], IN_SUC_EOF_DES_ADDR_CH\\[0-4\\], IN_ERR_EOF_DES_ADDR_CH\\[0-4\\], IN_DSCR_CH\\[0-4\\], IN_DSCR_BF0_CH\\[0-4\\], IN_DSCR_BF1_CH\\[0-4\\], IN_ARB_CH\\[0-4\\], IN_RO_PD_CONF_CH\\[0-4\\], IN_ETM_CONF_CH\\[0-4\\], IN_FIFO_CNT_CH\\[0-4\\], IN_POP_DATA_CNT_CH\\[0-4\\], IN_XADDR_CH\\[0-4\\], IN_BUF_HB_RCV_CH\\[0-4\\]"]
    #[inline(always)]
    pub fn in_ch_iter(self) -> crate::ArrayIter<IN_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1280), 256, 5) }
    }
    #[doc = "0xa00..0xa90 - Cluster IN_CH5, containing IN_CONF0_CH5, IN_CONF1_CH5, IN_CONF2_CH5, IN_CONF3_CH5, IN_INT_RAW_CH5, IN_INT_ENA_CH5, IN_INT_ST_CH5, IN_INT_CLR_CH5, INFIFO_STATUS_CH5, IN_POP_CH5, IN_STATE_CH5, IN_ARB_CH5, IN_FIFO_CNT_CH5, IN_POP_DATA_CNT_CH5, IN_XADDR_CH5, IN_BUF_HB_RCV_CH5"]
    #[inline(always)]
    pub const fn in_ch5(self) -> IN_CH5 {
        unsafe { <IN_CH5>::from_ptr(self.ptr.wrapping_add(2560).cast()) }
    }
    #[doc = "0xb00 - inter memory axi err register"]
    #[inline(always)]
    pub const fn inter_axi_err(self) -> INTER_AXI_ERR {
        unsafe { <INTER_AXI_ERR>::from_ptr(self.ptr.wrapping_add(2816).cast()) }
    }
    #[doc = "0xb04 - exter memory axi err register"]
    #[inline(always)]
    pub const fn exter_axi_err(self) -> EXTER_AXI_ERR {
        unsafe { <EXTER_AXI_ERR>::from_ptr(self.ptr.wrapping_add(2820).cast()) }
    }
    #[doc = "0xb08 - axi reset config register"]
    #[inline(always)]
    pub const fn rst_conf(self) -> RST_CONF {
        unsafe { <RST_CONF>::from_ptr(self.ptr.wrapping_add(2824).cast()) }
    }
    #[doc = "0xb0c - Start address of inter memory range0 register"]
    #[inline(always)]
    pub const fn inter_mem_start_addr0(self) -> INTER_MEM_START_ADDR0 {
        unsafe { <INTER_MEM_START_ADDR0>::from_ptr(self.ptr.wrapping_add(2828).cast()) }
    }
    #[doc = "0xb10 - end address of inter memory range0 register"]
    #[inline(always)]
    pub const fn inter_mem_end_addr0(self) -> INTER_MEM_END_ADDR0 {
        unsafe { <INTER_MEM_END_ADDR0>::from_ptr(self.ptr.wrapping_add(2832).cast()) }
    }
    #[doc = "0xb14 - Start address of inter memory range1 register"]
    #[inline(always)]
    pub const fn inter_mem_start_addr1(self) -> INTER_MEM_START_ADDR1 {
        unsafe { <INTER_MEM_START_ADDR1>::from_ptr(self.ptr.wrapping_add(2836).cast()) }
    }
    #[doc = "0xb18 - end address of inter memory range1 register"]
    #[inline(always)]
    pub const fn inter_mem_end_addr1(self) -> INTER_MEM_END_ADDR1 {
        unsafe { <INTER_MEM_END_ADDR1>::from_ptr(self.ptr.wrapping_add(2840).cast()) }
    }
    #[doc = "0xb20 - Start address of exter memory range0 register"]
    #[inline(always)]
    pub const fn exter_mem_start_addr0(self) -> EXTER_MEM_START_ADDR0 {
        unsafe { <EXTER_MEM_START_ADDR0>::from_ptr(self.ptr.wrapping_add(2848).cast()) }
    }
    #[doc = "0xb24 - end address of exter memory range0 register"]
    #[inline(always)]
    pub const fn exter_mem_end_addr0(self) -> EXTER_MEM_END_ADDR0 {
        unsafe { <EXTER_MEM_END_ADDR0>::from_ptr(self.ptr.wrapping_add(2852).cast()) }
    }
    #[doc = "0xb28 - Start address of exter memory range1 register"]
    #[inline(always)]
    pub const fn exter_mem_start_addr1(self) -> EXTER_MEM_START_ADDR1 {
        unsafe { <EXTER_MEM_START_ADDR1>::from_ptr(self.ptr.wrapping_add(2856).cast()) }
    }
    #[doc = "0xb2c - end address of exter memory range1 register"]
    #[inline(always)]
    pub const fn exter_mem_end_addr1(self) -> EXTER_MEM_END_ADDR1 {
        unsafe { <EXTER_MEM_END_ADDR1>::from_ptr(self.ptr.wrapping_add(2860).cast()) }
    }
    #[doc = "0xb30 - reserved"]
    #[inline(always)]
    pub const fn out_arb_config(self) -> OUT_ARB_CONFIG {
        unsafe { <OUT_ARB_CONFIG>::from_ptr(self.ptr.wrapping_add(2864).cast()) }
    }
    #[doc = "0xb34 - reserved"]
    #[inline(always)]
    pub const fn in_arb_config(self) -> IN_ARB_CONFIG {
        unsafe { <IN_ARB_CONFIG>::from_ptr(self.ptr.wrapping_add(2868).cast()) }
    }
    #[doc = "0xb3c - reserved"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(2876).cast()) }
    }
    #[doc = "0xb50 - counter reset register"]
    #[inline(always)]
    pub const fn counter_rst(self) -> COUNTER_RST {
        unsafe { <COUNTER_RST>::from_ptr(self.ptr.wrapping_add(2896).cast()) }
    }
    #[doc = "0xb54 - rx ch0 counter register"]
    #[inline(always)]
    pub const fn rx_ch0_counter(self) -> RX_CH0_COUNTER {
        unsafe { <RX_CH0_COUNTER>::from_ptr(self.ptr.wrapping_add(2900).cast()) }
    }
    #[doc = "0xb58 - rx ch1 counter register"]
    #[inline(always)]
    pub const fn rx_ch1_counter(self) -> RX_CH1_COUNTER {
        unsafe { <RX_CH1_COUNTER>::from_ptr(self.ptr.wrapping_add(2904).cast()) }
    }
    #[doc = "0xb5c - rx ch2 counter register"]
    #[inline(always)]
    pub const fn rx_ch2_counter(self) -> RX_CH2_COUNTER {
        unsafe { <RX_CH2_COUNTER>::from_ptr(self.ptr.wrapping_add(2908).cast()) }
    }
    #[doc = "0xb60 - rx ch5 counter register"]
    #[inline(always)]
    pub const fn rx_ch5_counter(self) -> RX_CH5_COUNTER {
        unsafe { <RX_CH5_COUNTER>::from_ptr(self.ptr.wrapping_add(2912).cast()) }
    }
    #[doc = "0xb64 - image pbyte register"]
    #[inline(always)]
    pub const fn pbyte(self) -> PBYTE {
        unsafe { <PBYTE>::from_ptr(self.ptr.wrapping_add(2916).cast()) }
    }
    #[doc = "0xb68 - channel debug enable register"]
    #[inline(always)]
    pub const fn ch_dbg_en(self) -> CH_DBG_EN {
        unsafe { <CH_DBG_EN>::from_ptr(self.ptr.wrapping_add(2920).cast()) }
    }
    #[doc = "0xb6c - out channel 0 debug data register"]
    #[inline(always)]
    pub const fn out_ch0_dbg_data_l(self) -> OUT_CH0_DBG_DATA_L {
        unsafe { <OUT_CH0_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(2924).cast()) }
    }
    #[doc = "0xb70 - out channel 0 debug data register"]
    #[inline(always)]
    pub const fn out_ch0_dbg_data_h(self) -> OUT_CH0_DBG_DATA_H {
        unsafe { <OUT_CH0_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(2928).cast()) }
    }
    #[doc = "0xb74 - out channel 1 debug data register"]
    #[inline(always)]
    pub const fn out_ch1_dbg_data_l(self) -> OUT_CH1_DBG_DATA_L {
        unsafe { <OUT_CH1_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(2932).cast()) }
    }
    #[doc = "0xb78 - out channel 1 debug data register"]
    #[inline(always)]
    pub const fn out_ch1_dbg_data_h(self) -> OUT_CH1_DBG_DATA_H {
        unsafe { <OUT_CH1_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(2936).cast()) }
    }
    #[doc = "0xb7c - out channel 2 debug data register"]
    #[inline(always)]
    pub const fn out_ch2_dbg_data_l(self) -> OUT_CH2_DBG_DATA_L {
        unsafe { <OUT_CH2_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(2940).cast()) }
    }
    #[doc = "0xb80 - out channel 2 debug data register"]
    #[inline(always)]
    pub const fn out_ch2_dbg_data_h(self) -> OUT_CH2_DBG_DATA_H {
        unsafe { <OUT_CH2_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(2944).cast()) }
    }
    #[doc = "0xb84 - out channel 3 debug data register"]
    #[inline(always)]
    pub const fn out_ch3_dbg_data_l(self) -> OUT_CH3_DBG_DATA_L {
        unsafe { <OUT_CH3_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(2948).cast()) }
    }
    #[doc = "0xb88 - out channel 3 debug data register"]
    #[inline(always)]
    pub const fn out_ch3_dbg_data_h(self) -> OUT_CH3_DBG_DATA_H {
        unsafe { <OUT_CH3_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(2952).cast()) }
    }
    #[doc = "0xb8c - out channel 4 debug data register"]
    #[inline(always)]
    pub const fn out_ch4_dbg_data_l(self) -> OUT_CH4_DBG_DATA_L {
        unsafe { <OUT_CH4_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(2956).cast()) }
    }
    #[doc = "0xb90 - out channel 4 debug data register"]
    #[inline(always)]
    pub const fn out_ch4_dbg_data_h(self) -> OUT_CH4_DBG_DATA_H {
        unsafe { <OUT_CH4_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(2960).cast()) }
    }
    #[doc = "0xb94 - in channel 0 debug data register"]
    #[inline(always)]
    pub const fn in_ch0_dbg_data_l(self) -> IN_CH0_DBG_DATA_L {
        unsafe { <IN_CH0_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(2964).cast()) }
    }
    #[doc = "0xb98 - in channel 0 debug data register"]
    #[inline(always)]
    pub const fn in_ch0_dbg_data_h(self) -> IN_CH0_DBG_DATA_H {
        unsafe { <IN_CH0_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(2968).cast()) }
    }
    #[doc = "0xb9c - in channel 1 debug data register"]
    #[inline(always)]
    pub const fn in_ch1_dbg_data_l(self) -> IN_CH1_DBG_DATA_L {
        unsafe { <IN_CH1_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(2972).cast()) }
    }
    #[doc = "0xba0 - in channel 1 debug data register"]
    #[inline(always)]
    pub const fn in_ch1_dbg_data_h(self) -> IN_CH1_DBG_DATA_H {
        unsafe { <IN_CH1_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(2976).cast()) }
    }
    #[doc = "0xba4 - in channel 2 debug data register"]
    #[inline(always)]
    pub const fn in_ch2_dbg_data_l(self) -> IN_CH2_DBG_DATA_L {
        unsafe { <IN_CH2_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(2980).cast()) }
    }
    #[doc = "0xba8 - in channel 2 debug data register"]
    #[inline(always)]
    pub const fn in_ch2_dbg_data_h(self) -> IN_CH2_DBG_DATA_H {
        unsafe { <IN_CH2_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(2984).cast()) }
    }
    #[doc = "0xbac - in channel 3 debug data register"]
    #[inline(always)]
    pub const fn in_ch3_dbg_data_l(self) -> IN_CH3_DBG_DATA_L {
        unsafe { <IN_CH3_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(2988).cast()) }
    }
    #[doc = "0xbb0 - in channel 3 debug data register"]
    #[inline(always)]
    pub const fn in_ch3_dbg_data_h(self) -> IN_CH3_DBG_DATA_H {
        unsafe { <IN_CH3_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(2992).cast()) }
    }
    #[doc = "0xbb4 - in channel 4 debug data register"]
    #[inline(always)]
    pub const fn in_ch4_dbg_data_l(self) -> IN_CH4_DBG_DATA_L {
        unsafe { <IN_CH4_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(2996).cast()) }
    }
    #[doc = "0xbb8 - in channel 4 debug data register"]
    #[inline(always)]
    pub const fn in_ch4_dbg_data_h(self) -> IN_CH4_DBG_DATA_H {
        unsafe { <IN_CH4_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(3000).cast()) }
    }
    #[doc = "0xbbc - in channel 5 debug data register"]
    #[inline(always)]
    pub const fn in_ch5_dbg_data_l(self) -> IN_CH5_DBG_DATA_L {
        unsafe { <IN_CH5_DBG_DATA_L>::from_ptr(self.ptr.wrapping_add(3004).cast()) }
    }
    #[doc = "0xbc0 - in channel 5 debug data register"]
    #[inline(always)]
    pub const fn in_ch5_dbg_data_h(self) -> IN_CH5_DBG_DATA_H {
        unsafe { <IN_CH5_DBG_DATA_H>::from_ptr(self.ptr.wrapping_add(3008).cast()) }
    }
}
#[doc = "Cluster OUT_CH%s, containing OUT_CONF0_CH?, OUT_INT_RAW_CH?, OUT_INT_ENA_CH?, OUT_INT_ST_CH?, OUT_INT_CLR_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CONF_CH?, OUT_LINK_ADDR_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_ARB_CH?, OUT_RO_STATUS_CH?, OUT_RO_PD_CONF_CH?, OUT_MODE_ENABLE_CH?, OUT_MODE_YUV_CH?, OUT_ETM_CONF_CH?, OUT_BUF_LEN_CH?, OUT_FIFO_BCNT_CH?, OUT_PUSH_BYTECNT_CH?, OUT_XADDR_CH?, OUT_BLOCK_BUF_LEN_CH?"]
pub use self::out_ch::OUT_CH;
#[doc = r"Cluster"]
#[doc = "Cluster OUT_CH%s, containing OUT_CONF0_CH?, OUT_INT_RAW_CH?, OUT_INT_ENA_CH?, OUT_INT_ST_CH?, OUT_INT_CLR_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CONF_CH?, OUT_LINK_ADDR_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_ARB_CH?, OUT_RO_STATUS_CH?, OUT_RO_PD_CONF_CH?, OUT_MODE_ENABLE_CH?, OUT_MODE_YUV_CH?, OUT_ETM_CONF_CH?, OUT_BUF_LEN_CH?, OUT_FIFO_BCNT_CH?, OUT_PUSH_BYTECNT_CH?, OUT_XADDR_CH?, OUT_BLOCK_BUF_LEN_CH?"]
pub mod out_ch;
#[doc = "Cluster IN_CH%s, containing IN_CONF0_CH\\[0-4\\], IN_INT_RAW_CH\\[0-4\\], IN_INT_ENA_CH\\[0-4\\], IN_INT_ST_CH\\[0-4\\], IN_INT_CLR_CH\\[0-4\\], INFIFO_STATUS_CH\\[0-4\\], IN_POP_CH\\[0-4\\], IN_LINK_CONF_CH\\[0-4\\], IN_LINK_ADDR_CH\\[0-4\\], IN_STATE_CH\\[0-4\\], IN_SUC_EOF_DES_ADDR_CH\\[0-4\\], IN_ERR_EOF_DES_ADDR_CH\\[0-4\\], IN_DSCR_CH\\[0-4\\], IN_DSCR_BF0_CH\\[0-4\\], IN_DSCR_BF1_CH\\[0-4\\], IN_ARB_CH\\[0-4\\], IN_RO_PD_CONF_CH\\[0-4\\], IN_ETM_CONF_CH\\[0-4\\], IN_FIFO_CNT_CH\\[0-4\\], IN_POP_DATA_CNT_CH\\[0-4\\], IN_XADDR_CH\\[0-4\\], IN_BUF_HB_RCV_CH\\[0-4\\]"]
pub use self::in_ch::IN_CH;
#[doc = r"Cluster"]
#[doc = "Cluster IN_CH%s, containing IN_CONF0_CH\\[0-4\\], IN_INT_RAW_CH\\[0-4\\], IN_INT_ENA_CH\\[0-4\\], IN_INT_ST_CH\\[0-4\\], IN_INT_CLR_CH\\[0-4\\], INFIFO_STATUS_CH\\[0-4\\], IN_POP_CH\\[0-4\\], IN_LINK_CONF_CH\\[0-4\\], IN_LINK_ADDR_CH\\[0-4\\], IN_STATE_CH\\[0-4\\], IN_SUC_EOF_DES_ADDR_CH\\[0-4\\], IN_ERR_EOF_DES_ADDR_CH\\[0-4\\], IN_DSCR_CH\\[0-4\\], IN_DSCR_BF0_CH\\[0-4\\], IN_DSCR_BF1_CH\\[0-4\\], IN_ARB_CH\\[0-4\\], IN_RO_PD_CONF_CH\\[0-4\\], IN_ETM_CONF_CH\\[0-4\\], IN_FIFO_CNT_CH\\[0-4\\], IN_POP_DATA_CNT_CH\\[0-4\\], IN_XADDR_CH\\[0-4\\], IN_BUF_HB_RCV_CH\\[0-4\\]"]
pub mod in_ch;
#[doc = "Cluster IN_CH5, containing IN_CONF0_CH5, IN_CONF1_CH5, IN_CONF2_CH5, IN_CONF3_CH5, IN_INT_RAW_CH5, IN_INT_ENA_CH5, IN_INT_ST_CH5, IN_INT_CLR_CH5, INFIFO_STATUS_CH5, IN_POP_CH5, IN_STATE_CH5, IN_ARB_CH5, IN_FIFO_CNT_CH5, IN_POP_DATA_CNT_CH5, IN_XADDR_CH5, IN_BUF_HB_RCV_CH5"]
pub use self::in_ch5::IN_CH5;
#[doc = r"Cluster"]
#[doc = "Cluster IN_CH5, containing IN_CONF0_CH5, IN_CONF1_CH5, IN_CONF2_CH5, IN_CONF3_CH5, IN_INT_RAW_CH5, IN_INT_ENA_CH5, IN_INT_ST_CH5, IN_INT_CLR_CH5, INFIFO_STATUS_CH5, IN_POP_CH5, IN_STATE_CH5, IN_ARB_CH5, IN_FIFO_CNT_CH5, IN_POP_DATA_CNT_CH5, IN_XADDR_CH5, IN_BUF_HB_RCV_CH5"]
pub mod in_ch5;
#[doc = "inter memory axi err register\n\nRead-only, reset value `0`. Fields: [`R`](inter_axi_err::R)."]
pub type INTER_AXI_ERR = crate::Reg<inter_axi_err::INTER_AXI_ERR_SPEC>;
#[doc = "inter memory axi err register"]
pub mod inter_axi_err;
#[doc = "exter memory axi err register\n\nRead-only, reset value `0`. Fields: [`R`](exter_axi_err::R)."]
pub type EXTER_AXI_ERR = crate::Reg<exter_axi_err::EXTER_AXI_ERR_SPEC>;
#[doc = "exter memory axi err register"]
pub mod exter_axi_err;
#[doc = "axi reset config register\n\nRead-write, reset value `0`. Fields: [`R`](rst_conf::R), [`W`](rst_conf::W)."]
pub type RST_CONF = crate::Reg<rst_conf::RST_CONF_SPEC>;
#[doc = "axi reset config register"]
pub mod rst_conf;
#[doc = "Start address of inter memory range0 register\n\nRead-write, reset value `0x3010_0000`. Fields: [`R`](inter_mem_start_addr0::R), [`W`](inter_mem_start_addr0::W)."]
pub type INTER_MEM_START_ADDR0 = crate::Reg<inter_mem_start_addr0::INTER_MEM_START_ADDR0_SPEC>;
#[doc = "Start address of inter memory range0 register"]
pub mod inter_mem_start_addr0;
#[doc = "end address of inter memory range0 register\n\nRead-write, reset value `0x8fff_ffff`. Fields: [`R`](inter_mem_end_addr0::R), [`W`](inter_mem_end_addr0::W)."]
pub type INTER_MEM_END_ADDR0 = crate::Reg<inter_mem_end_addr0::INTER_MEM_END_ADDR0_SPEC>;
#[doc = "end address of inter memory range0 register"]
pub mod inter_mem_end_addr0;
#[doc = "Start address of inter memory range1 register\n\nRead-write, reset value `0x3010_0000`. Fields: [`R`](inter_mem_start_addr1::R), [`W`](inter_mem_start_addr1::W)."]
pub type INTER_MEM_START_ADDR1 = crate::Reg<inter_mem_start_addr1::INTER_MEM_START_ADDR1_SPEC>;
#[doc = "Start address of inter memory range1 register"]
pub mod inter_mem_start_addr1;
#[doc = "end address of inter memory range1 register\n\nRead-write, reset value `0x8fff_ffff`. Fields: [`R`](inter_mem_end_addr1::R), [`W`](inter_mem_end_addr1::W)."]
pub type INTER_MEM_END_ADDR1 = crate::Reg<inter_mem_end_addr1::INTER_MEM_END_ADDR1_SPEC>;
#[doc = "end address of inter memory range1 register"]
pub mod inter_mem_end_addr1;
#[doc = "Start address of exter memory range0 register\n\nRead-write, reset value `0x3010_0000`. Fields: [`R`](exter_mem_start_addr0::R), [`W`](exter_mem_start_addr0::W)."]
pub type EXTER_MEM_START_ADDR0 = crate::Reg<exter_mem_start_addr0::EXTER_MEM_START_ADDR0_SPEC>;
#[doc = "Start address of exter memory range0 register"]
pub mod exter_mem_start_addr0;
#[doc = "end address of exter memory range0 register\n\nRead-write, reset value `0x8fff_ffff`. Fields: [`R`](exter_mem_end_addr0::R), [`W`](exter_mem_end_addr0::W)."]
pub type EXTER_MEM_END_ADDR0 = crate::Reg<exter_mem_end_addr0::EXTER_MEM_END_ADDR0_SPEC>;
#[doc = "end address of exter memory range0 register"]
pub mod exter_mem_end_addr0;
#[doc = "Start address of exter memory range1 register\n\nRead-write, reset value `0x3010_0000`. Fields: [`R`](exter_mem_start_addr1::R), [`W`](exter_mem_start_addr1::W)."]
pub type EXTER_MEM_START_ADDR1 = crate::Reg<exter_mem_start_addr1::EXTER_MEM_START_ADDR1_SPEC>;
#[doc = "Start address of exter memory range1 register"]
pub mod exter_mem_start_addr1;
#[doc = "end address of exter memory range1 register\n\nRead-write, reset value `0x8fff_ffff`. Fields: [`R`](exter_mem_end_addr1::R), [`W`](exter_mem_end_addr1::W)."]
pub type EXTER_MEM_END_ADDR1 = crate::Reg<exter_mem_end_addr1::EXTER_MEM_END_ADDR1_SPEC>;
#[doc = "end address of exter memory range1 register"]
pub mod exter_mem_end_addr1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](out_arb_config::R), [`W`](out_arb_config::W)."]
pub type OUT_ARB_CONFIG = crate::Reg<out_arb_config::OUT_ARB_CONFIG_SPEC>;
#[doc = "reserved"]
pub mod out_arb_config;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](in_arb_config::R), [`W`](in_arb_config::W)."]
pub type IN_ARB_CONFIG = crate::Reg<in_arb_config::IN_ARB_CONFIG_SPEC>;
#[doc = "reserved"]
pub mod in_arb_config;
#[doc = "reserved\n\nRead-write, reset value `0x2023_0403`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "reserved"]
pub mod date;
#[doc = "counter reset register\n\nRead-write, reset value `0`. Fields: [`R`](counter_rst::R), [`W`](counter_rst::W)."]
pub type COUNTER_RST = crate::Reg<counter_rst::COUNTER_RST_SPEC>;
#[doc = "counter reset register"]
pub mod counter_rst;
#[doc = "rx ch0 counter register\n\nRead-only, reset value `0`. Fields: [`R`](rx_ch0_counter::R)."]
pub type RX_CH0_COUNTER = crate::Reg<rx_ch0_counter::RX_CH0_COUNTER_SPEC>;
#[doc = "rx ch0 counter register"]
pub mod rx_ch0_counter;
#[doc = "rx ch1 counter register\n\nRead-only, reset value `0`. Fields: [`R`](rx_ch1_counter::R)."]
pub type RX_CH1_COUNTER = crate::Reg<rx_ch1_counter::RX_CH1_COUNTER_SPEC>;
#[doc = "rx ch1 counter register"]
pub mod rx_ch1_counter;
#[doc = "rx ch2 counter register\n\nRead-only, reset value `0`. Fields: [`R`](rx_ch2_counter::R)."]
pub type RX_CH2_COUNTER = crate::Reg<rx_ch2_counter::RX_CH2_COUNTER_SPEC>;
#[doc = "rx ch2 counter register"]
pub mod rx_ch2_counter;
#[doc = "rx ch5 counter register\n\nRead-only, reset value `0`. Fields: [`R`](rx_ch5_counter::R)."]
pub type RX_CH5_COUNTER = crate::Reg<rx_ch5_counter::RX_CH5_COUNTER_SPEC>;
#[doc = "rx ch5 counter register"]
pub mod rx_ch5_counter;
#[doc = "image pbyte register\n\nRead-write, reset value `0x02`. Fields: [`R`](pbyte::R), [`W`](pbyte::W)."]
pub type PBYTE = crate::Reg<pbyte::PBYTE_SPEC>;
#[doc = "image pbyte register"]
pub mod pbyte;
#[doc = "channel debug enable register\n\nRead-write, reset value `0`. Fields: [`R`](ch_dbg_en::R), [`W`](ch_dbg_en::W)."]
pub type CH_DBG_EN = crate::Reg<ch_dbg_en::CH_DBG_EN_SPEC>;
#[doc = "channel debug enable register"]
pub mod ch_dbg_en;
#[doc = "out channel 0 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](out_ch0_dbg_data_l::R), [`W`](out_ch0_dbg_data_l::W)."]
pub type OUT_CH0_DBG_DATA_L = crate::Reg<out_ch0_dbg_data_l::OUT_CH0_DBG_DATA_L_SPEC>;
#[doc = "out channel 0 debug data register"]
pub mod out_ch0_dbg_data_l;
#[doc = "out channel 0 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](out_ch0_dbg_data_h::R), [`W`](out_ch0_dbg_data_h::W)."]
pub type OUT_CH0_DBG_DATA_H = crate::Reg<out_ch0_dbg_data_h::OUT_CH0_DBG_DATA_H_SPEC>;
#[doc = "out channel 0 debug data register"]
pub mod out_ch0_dbg_data_h;
#[doc = "out channel 1 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](out_ch1_dbg_data_l::R), [`W`](out_ch1_dbg_data_l::W)."]
pub type OUT_CH1_DBG_DATA_L = crate::Reg<out_ch1_dbg_data_l::OUT_CH1_DBG_DATA_L_SPEC>;
#[doc = "out channel 1 debug data register"]
pub mod out_ch1_dbg_data_l;
#[doc = "out channel 1 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](out_ch1_dbg_data_h::R), [`W`](out_ch1_dbg_data_h::W)."]
pub type OUT_CH1_DBG_DATA_H = crate::Reg<out_ch1_dbg_data_h::OUT_CH1_DBG_DATA_H_SPEC>;
#[doc = "out channel 1 debug data register"]
pub mod out_ch1_dbg_data_h;
#[doc = "out channel 2 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](out_ch2_dbg_data_l::R), [`W`](out_ch2_dbg_data_l::W)."]
pub type OUT_CH2_DBG_DATA_L = crate::Reg<out_ch2_dbg_data_l::OUT_CH2_DBG_DATA_L_SPEC>;
#[doc = "out channel 2 debug data register"]
pub mod out_ch2_dbg_data_l;
#[doc = "out channel 2 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](out_ch2_dbg_data_h::R), [`W`](out_ch2_dbg_data_h::W)."]
pub type OUT_CH2_DBG_DATA_H = crate::Reg<out_ch2_dbg_data_h::OUT_CH2_DBG_DATA_H_SPEC>;
#[doc = "out channel 2 debug data register"]
pub mod out_ch2_dbg_data_h;
#[doc = "out channel 3 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](out_ch3_dbg_data_l::R), [`W`](out_ch3_dbg_data_l::W)."]
pub type OUT_CH3_DBG_DATA_L = crate::Reg<out_ch3_dbg_data_l::OUT_CH3_DBG_DATA_L_SPEC>;
#[doc = "out channel 3 debug data register"]
pub mod out_ch3_dbg_data_l;
#[doc = "out channel 3 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](out_ch3_dbg_data_h::R), [`W`](out_ch3_dbg_data_h::W)."]
pub type OUT_CH3_DBG_DATA_H = crate::Reg<out_ch3_dbg_data_h::OUT_CH3_DBG_DATA_H_SPEC>;
#[doc = "out channel 3 debug data register"]
pub mod out_ch3_dbg_data_h;
#[doc = "out channel 4 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](out_ch4_dbg_data_l::R), [`W`](out_ch4_dbg_data_l::W)."]
pub type OUT_CH4_DBG_DATA_L = crate::Reg<out_ch4_dbg_data_l::OUT_CH4_DBG_DATA_L_SPEC>;
#[doc = "out channel 4 debug data register"]
pub mod out_ch4_dbg_data_l;
#[doc = "out channel 4 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](out_ch4_dbg_data_h::R), [`W`](out_ch4_dbg_data_h::W)."]
pub type OUT_CH4_DBG_DATA_H = crate::Reg<out_ch4_dbg_data_h::OUT_CH4_DBG_DATA_H_SPEC>;
#[doc = "out channel 4 debug data register"]
pub mod out_ch4_dbg_data_h;
#[doc = "in channel 0 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch0_dbg_data_l::R), [`W`](in_ch0_dbg_data_l::W)."]
pub type IN_CH0_DBG_DATA_L = crate::Reg<in_ch0_dbg_data_l::IN_CH0_DBG_DATA_L_SPEC>;
#[doc = "in channel 0 debug data register"]
pub mod in_ch0_dbg_data_l;
#[doc = "in channel 0 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch0_dbg_data_h::R), [`W`](in_ch0_dbg_data_h::W)."]
pub type IN_CH0_DBG_DATA_H = crate::Reg<in_ch0_dbg_data_h::IN_CH0_DBG_DATA_H_SPEC>;
#[doc = "in channel 0 debug data register"]
pub mod in_ch0_dbg_data_h;
#[doc = "in channel 1 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch1_dbg_data_l::R), [`W`](in_ch1_dbg_data_l::W)."]
pub type IN_CH1_DBG_DATA_L = crate::Reg<in_ch1_dbg_data_l::IN_CH1_DBG_DATA_L_SPEC>;
#[doc = "in channel 1 debug data register"]
pub mod in_ch1_dbg_data_l;
#[doc = "in channel 1 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch1_dbg_data_h::R), [`W`](in_ch1_dbg_data_h::W)."]
pub type IN_CH1_DBG_DATA_H = crate::Reg<in_ch1_dbg_data_h::IN_CH1_DBG_DATA_H_SPEC>;
#[doc = "in channel 1 debug data register"]
pub mod in_ch1_dbg_data_h;
#[doc = "in channel 2 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch2_dbg_data_l::R), [`W`](in_ch2_dbg_data_l::W)."]
pub type IN_CH2_DBG_DATA_L = crate::Reg<in_ch2_dbg_data_l::IN_CH2_DBG_DATA_L_SPEC>;
#[doc = "in channel 2 debug data register"]
pub mod in_ch2_dbg_data_l;
#[doc = "in channel 2 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch2_dbg_data_h::R), [`W`](in_ch2_dbg_data_h::W)."]
pub type IN_CH2_DBG_DATA_H = crate::Reg<in_ch2_dbg_data_h::IN_CH2_DBG_DATA_H_SPEC>;
#[doc = "in channel 2 debug data register"]
pub mod in_ch2_dbg_data_h;
#[doc = "in channel 3 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch3_dbg_data_l::R), [`W`](in_ch3_dbg_data_l::W)."]
pub type IN_CH3_DBG_DATA_L = crate::Reg<in_ch3_dbg_data_l::IN_CH3_DBG_DATA_L_SPEC>;
#[doc = "in channel 3 debug data register"]
pub mod in_ch3_dbg_data_l;
#[doc = "in channel 3 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch3_dbg_data_h::R), [`W`](in_ch3_dbg_data_h::W)."]
pub type IN_CH3_DBG_DATA_H = crate::Reg<in_ch3_dbg_data_h::IN_CH3_DBG_DATA_H_SPEC>;
#[doc = "in channel 3 debug data register"]
pub mod in_ch3_dbg_data_h;
#[doc = "in channel 4 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch4_dbg_data_l::R), [`W`](in_ch4_dbg_data_l::W)."]
pub type IN_CH4_DBG_DATA_L = crate::Reg<in_ch4_dbg_data_l::IN_CH4_DBG_DATA_L_SPEC>;
#[doc = "in channel 4 debug data register"]
pub mod in_ch4_dbg_data_l;
#[doc = "in channel 4 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch4_dbg_data_h::R), [`W`](in_ch4_dbg_data_h::W)."]
pub type IN_CH4_DBG_DATA_H = crate::Reg<in_ch4_dbg_data_h::IN_CH4_DBG_DATA_H_SPEC>;
#[doc = "in channel 4 debug data register"]
pub mod in_ch4_dbg_data_h;
#[doc = "in channel 5 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch5_dbg_data_l::R), [`W`](in_ch5_dbg_data_l::W)."]
pub type IN_CH5_DBG_DATA_L = crate::Reg<in_ch5_dbg_data_l::IN_CH5_DBG_DATA_L_SPEC>;
#[doc = "in channel 5 debug data register"]
pub mod in_ch5_dbg_data_l;
#[doc = "in channel 5 debug data register\n\nRead-write, reset value `0`. Fields: [`R`](in_ch5_dbg_data_h::R), [`W`](in_ch5_dbg_data_h::W)."]
pub type IN_CH5_DBG_DATA_H = crate::Reg<in_ch5_dbg_data_h::IN_CH5_DBG_DATA_H_SPEC>;
#[doc = "in channel 5 debug data register"]
pub mod in_ch5_dbg_data_h;
