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
    #[doc = "0x00..0x30 - Cluster IN_INT_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?"]
    #[inline(always)]
    pub const fn in_int_ch(self, n: usize) -> IN_INT_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_INT_CH>::from_ptr(self.ptr.wrapping_add(0 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x30 - Cluster IN_INT_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?"]
    #[inline(always)]
    pub fn in_int_ch_iter(self) -> crate::ArrayIter<IN_INT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 16, 3) }
    }
    #[doc = "0x30..0x60 - Cluster OUT_INT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?"]
    #[inline(always)]
    pub const fn out_int_ch(self, n: usize) -> OUT_INT_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OUT_INT_CH>::from_ptr(self.ptr.wrapping_add(48 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x60 - Cluster OUT_INT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?"]
    #[inline(always)]
    pub fn out_int_ch_iter(self) -> crate::ArrayIter<OUT_INT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 16, 3) }
    }
    #[doc = "0x60 - only for test"]
    #[inline(always)]
    pub const fn ahb_test(self) -> AHB_TEST {
        unsafe { <AHB_TEST>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - reserved"]
    #[inline(always)]
    pub const fn misc_conf(self) -> MISC_CONF {
        unsafe { <MISC_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x70..0x2b0 - Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PERI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PERI_CH?, OUT_PERI_SEL_CH?"]
    #[inline(always)]
    pub const fn ch(self, n: usize) -> CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <CH>::from_ptr(self.ptr.wrapping_add(112 + n * 192).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x70..0x2b0 - Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PERI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PERI_CH?, OUT_PERI_SEL_CH?"]
    #[inline(always)]
    pub fn ch_iter(self) -> crate::ArrayIter<CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(112), 192, 3) }
    }
    #[doc = "0x2bc..0x2c8 - This register is used to config ch%s crc initial data(max 32 bit)"]
    #[inline(always)]
    pub const fn out_crc_init_data_ch(self, n: usize) -> OUT_CRC_INIT_DATA_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OUT_CRC_INIT_DATA_CH>::from_ptr(self.ptr.wrapping_add(700 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2bc..0x2c8 - This register is used to config ch%s crc initial data(max 32 bit)"]
    #[inline(always)]
    pub fn out_crc_init_data_ch_iter(self) -> crate::ArrayIter<OUT_CRC_INIT_DATA_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(700), 40, 3) }
    }
    #[doc = "0x2c0..0x2cc - This register is used to confiig tx ch%s crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32"]
    #[inline(always)]
    pub const fn tx_crc_width_ch(self, n: usize) -> TX_CRC_WIDTH_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TX_CRC_WIDTH_CH>::from_ptr(self.ptr.wrapping_add(704 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2c0..0x2cc - This register is used to confiig tx ch%s crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32"]
    #[inline(always)]
    pub fn tx_crc_width_ch_iter(self) -> crate::ArrayIter<TX_CRC_WIDTH_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(704), 40, 3) }
    }
    #[doc = "0x2c4..0x2d0 - This register is used to clear ch%s crc result"]
    #[inline(always)]
    pub const fn out_crc_clear_ch(self, n: usize) -> OUT_CRC_CLEAR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OUT_CRC_CLEAR_CH>::from_ptr(self.ptr.wrapping_add(708 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2c4..0x2d0 - This register is used to clear ch%s crc result"]
    #[inline(always)]
    pub fn out_crc_clear_ch_iter(self) -> crate::ArrayIter<OUT_CRC_CLEAR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(708), 40, 3) }
    }
    #[doc = "0x2c8..0x2d4 - This register is used to store ch%s crc result"]
    #[inline(always)]
    pub const fn out_crc_final_result_ch(self, n: usize) -> OUT_CRC_FINAL_RESULT_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OUT_CRC_FINAL_RESULT_CH>::from_ptr(self.ptr.wrapping_add(712 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2c8..0x2d4 - This register is used to store ch%s crc result"]
    #[inline(always)]
    pub fn out_crc_final_result_ch_iter(self) -> crate::ArrayIter<OUT_CRC_FINAL_RESULT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(712), 40, 3) }
    }
    #[doc = "0x2cc..0x2d8 - This resister is used to config ch%s crc en for every bit"]
    #[inline(always)]
    pub const fn tx_crc_en_wr_data_ch(self, n: usize) -> TX_CRC_EN_WR_DATA_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TX_CRC_EN_WR_DATA_CH>::from_ptr(self.ptr.wrapping_add(716 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2cc..0x2d8 - This resister is used to config ch%s crc en for every bit"]
    #[inline(always)]
    pub fn tx_crc_en_wr_data_ch_iter(self) -> crate::ArrayIter<TX_CRC_EN_WR_DATA_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(716), 40, 3) }
    }
    #[doc = "0x2d0..0x2dc - This register is used to config ch%s crc en addr"]
    #[inline(always)]
    pub const fn tx_crc_en_addr_ch(self, n: usize) -> TX_CRC_EN_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TX_CRC_EN_ADDR_CH>::from_ptr(self.ptr.wrapping_add(720 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2d0..0x2dc - This register is used to config ch%s crc en addr"]
    #[inline(always)]
    pub fn tx_crc_en_addr_ch_iter(self) -> crate::ArrayIter<TX_CRC_EN_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(720), 40, 3) }
    }
    #[doc = "0x2d4..0x2e0 - This register is used to config crc data_8bit en"]
    #[inline(always)]
    pub const fn tx_crc_data_en_wr_data_ch(self, n: usize) -> TX_CRC_DATA_EN_WR_DATA_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TX_CRC_DATA_EN_WR_DATA_CH>::from_ptr(self.ptr.wrapping_add(724 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2d4..0x2e0 - This register is used to config crc data_8bit en"]
    #[inline(always)]
    pub fn tx_crc_data_en_wr_data_ch_iter(self) -> crate::ArrayIter<TX_CRC_DATA_EN_WR_DATA_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(724), 40, 3) }
    }
    #[doc = "0x2d8..0x2e4 - This register is used to config addr of crc data_8bit en"]
    #[inline(always)]
    pub const fn tx_crc_data_en_addr_ch(self, n: usize) -> TX_CRC_DATA_EN_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <TX_CRC_DATA_EN_ADDR_CH>::from_ptr(self.ptr.wrapping_add(728 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2d8..0x2e4 - This register is used to config addr of crc data_8bit en"]
    #[inline(always)]
    pub fn tx_crc_data_en_addr_ch_iter(self) -> crate::ArrayIter<TX_CRC_DATA_EN_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(728), 40, 3) }
    }
    #[doc = "0x2dc - TX channel 0 arbitration weight configuration register"]
    #[inline(always)]
    pub const fn tx_ch_arb_weight_ch0(self) -> TX_CH_ARB_WEIGHT_CH0 {
        unsafe { <TX_CH_ARB_WEIGHT_CH0>::from_ptr(self.ptr.wrapping_add(732).cast()) }
    }
    #[doc = "0x2e0 - TX channel 0 weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn tx_arb_weight_opt_dir_ch0(self) -> TX_ARB_WEIGHT_OPT_DIR_CH0 {
        unsafe { <TX_ARB_WEIGHT_OPT_DIR_CH0>::from_ptr(self.ptr.wrapping_add(736).cast()) }
    }
    #[doc = "0x304 - TX channel 1 arbitration weight configuration register"]
    #[inline(always)]
    pub const fn tx_ch_arb_weight_ch1(self) -> TX_CH_ARB_WEIGHT_CH1 {
        unsafe { <TX_CH_ARB_WEIGHT_CH1>::from_ptr(self.ptr.wrapping_add(772).cast()) }
    }
    #[doc = "0x308 - TX channel 1 weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn tx_arb_weight_opt_dir_ch1(self) -> TX_ARB_WEIGHT_OPT_DIR_CH1 {
        unsafe { <TX_ARB_WEIGHT_OPT_DIR_CH1>::from_ptr(self.ptr.wrapping_add(776).cast()) }
    }
    #[doc = "0x32c - TX channel 2 arbitration weight configuration register"]
    #[inline(always)]
    pub const fn tx_ch_arb_weight_ch2(self) -> TX_CH_ARB_WEIGHT_CH2 {
        unsafe { <TX_CH_ARB_WEIGHT_CH2>::from_ptr(self.ptr.wrapping_add(812).cast()) }
    }
    #[doc = "0x330 - TX channel 2 weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn tx_arb_weight_opt_dir_ch2(self) -> TX_ARB_WEIGHT_OPT_DIR_CH2 {
        unsafe { <TX_ARB_WEIGHT_OPT_DIR_CH2>::from_ptr(self.ptr.wrapping_add(816).cast()) }
    }
    #[doc = "0x334..0x340 - This register is used to config ch%s crc initial data(max 32 bit)"]
    #[inline(always)]
    pub const fn in_crc_init_data_ch(self, n: usize) -> IN_CRC_INIT_DATA_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_CRC_INIT_DATA_CH>::from_ptr(self.ptr.wrapping_add(820 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x334..0x340 - This register is used to config ch%s crc initial data(max 32 bit)"]
    #[inline(always)]
    pub fn in_crc_init_data_ch_iter(self) -> crate::ArrayIter<IN_CRC_INIT_DATA_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(820), 40, 3) }
    }
    #[doc = "0x338..0x344 - This register is used to confiig rx ch%s crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32"]
    #[inline(always)]
    pub const fn rx_crc_width_ch(self, n: usize) -> RX_CRC_WIDTH_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <RX_CRC_WIDTH_CH>::from_ptr(self.ptr.wrapping_add(824 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x338..0x344 - This register is used to confiig rx ch%s crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32"]
    #[inline(always)]
    pub fn rx_crc_width_ch_iter(self) -> crate::ArrayIter<RX_CRC_WIDTH_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(824), 40, 3) }
    }
    #[doc = "0x33c..0x348 - This register is used to clear ch%s crc result"]
    #[inline(always)]
    pub const fn in_crc_clear_ch(self, n: usize) -> IN_CRC_CLEAR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_CRC_CLEAR_CH>::from_ptr(self.ptr.wrapping_add(828 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x33c..0x348 - This register is used to clear ch%s crc result"]
    #[inline(always)]
    pub fn in_crc_clear_ch_iter(self) -> crate::ArrayIter<IN_CRC_CLEAR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(828), 40, 3) }
    }
    #[doc = "0x340..0x34c - This register is used to store ch%s crc result"]
    #[inline(always)]
    pub const fn in_crc_final_result_ch(self, n: usize) -> IN_CRC_FINAL_RESULT_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_CRC_FINAL_RESULT_CH>::from_ptr(self.ptr.wrapping_add(832 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x340..0x34c - This register is used to store ch%s crc result"]
    #[inline(always)]
    pub fn in_crc_final_result_ch_iter(self) -> crate::ArrayIter<IN_CRC_FINAL_RESULT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(832), 40, 3) }
    }
    #[doc = "0x344..0x350 - This resister is used to config ch%s crc en for every bit"]
    #[inline(always)]
    pub const fn rx_crc_en_wr_data_ch(self, n: usize) -> RX_CRC_EN_WR_DATA_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <RX_CRC_EN_WR_DATA_CH>::from_ptr(self.ptr.wrapping_add(836 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x344..0x350 - This resister is used to config ch%s crc en for every bit"]
    #[inline(always)]
    pub fn rx_crc_en_wr_data_ch_iter(self) -> crate::ArrayIter<RX_CRC_EN_WR_DATA_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(836), 40, 3) }
    }
    #[doc = "0x348..0x354 - This register is used to config ch%s crc en addr"]
    #[inline(always)]
    pub const fn rx_crc_en_addr_ch(self, n: usize) -> RX_CRC_EN_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <RX_CRC_EN_ADDR_CH>::from_ptr(self.ptr.wrapping_add(840 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x348..0x354 - This register is used to config ch%s crc en addr"]
    #[inline(always)]
    pub fn rx_crc_en_addr_ch_iter(self) -> crate::ArrayIter<RX_CRC_EN_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(840), 40, 3) }
    }
    #[doc = "0x34c..0x358 - This register is used to config crc data_8bit en"]
    #[inline(always)]
    pub const fn rx_crc_data_en_wr_data_ch(self, n: usize) -> RX_CRC_DATA_EN_WR_DATA_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <RX_CRC_DATA_EN_WR_DATA_CH>::from_ptr(self.ptr.wrapping_add(844 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x34c..0x358 - This register is used to config crc data_8bit en"]
    #[inline(always)]
    pub fn rx_crc_data_en_wr_data_ch_iter(self) -> crate::ArrayIter<RX_CRC_DATA_EN_WR_DATA_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(844), 40, 3) }
    }
    #[doc = "0x350..0x35c - This register is used to config addr of crc data_8bit en"]
    #[inline(always)]
    pub const fn rx_crc_data_en_addr_ch(self, n: usize) -> RX_CRC_DATA_EN_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <RX_CRC_DATA_EN_ADDR_CH>::from_ptr(self.ptr.wrapping_add(848 + n * 40).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x350..0x35c - This register is used to config addr of crc data_8bit en"]
    #[inline(always)]
    pub fn rx_crc_data_en_addr_ch_iter(self) -> crate::ArrayIter<RX_CRC_DATA_EN_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(848), 40, 3) }
    }
    #[doc = "0x354 - RX channel 0 arbitration weight configuration register"]
    #[inline(always)]
    pub const fn rx_ch_arb_weight_ch0(self) -> RX_CH_ARB_WEIGHT_CH0 {
        unsafe { <RX_CH_ARB_WEIGHT_CH0>::from_ptr(self.ptr.wrapping_add(852).cast()) }
    }
    #[doc = "0x358 - RX channel 0 weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn rx_arb_weight_opt_dir_ch0(self) -> RX_ARB_WEIGHT_OPT_DIR_CH0 {
        unsafe { <RX_ARB_WEIGHT_OPT_DIR_CH0>::from_ptr(self.ptr.wrapping_add(856).cast()) }
    }
    #[doc = "0x37c - RX channel 1 arbitration weight configuration register"]
    #[inline(always)]
    pub const fn rx_ch_arb_weight_ch1(self) -> RX_CH_ARB_WEIGHT_CH1 {
        unsafe { <RX_CH_ARB_WEIGHT_CH1>::from_ptr(self.ptr.wrapping_add(892).cast()) }
    }
    #[doc = "0x380 - RX channel 1 weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn rx_arb_weight_opt_dir_ch1(self) -> RX_ARB_WEIGHT_OPT_DIR_CH1 {
        unsafe { <RX_ARB_WEIGHT_OPT_DIR_CH1>::from_ptr(self.ptr.wrapping_add(896).cast()) }
    }
    #[doc = "0x3a4 - RX channel 2 arbitration weight configuration register"]
    #[inline(always)]
    pub const fn rx_ch_arb_weight_ch2(self) -> RX_CH_ARB_WEIGHT_CH2 {
        unsafe { <RX_CH_ARB_WEIGHT_CH2>::from_ptr(self.ptr.wrapping_add(932).cast()) }
    }
    #[doc = "0x3a8 - RX channel 2 weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn rx_arb_weight_opt_dir_ch2(self) -> RX_ARB_WEIGHT_OPT_DIR_CH2 {
        unsafe { <RX_ARB_WEIGHT_OPT_DIR_CH2>::from_ptr(self.ptr.wrapping_add(936).cast()) }
    }
    #[doc = "0x3ac..0x3b8 - Link list descriptor address configuration of RX channel %s"]
    #[inline(always)]
    pub const fn in_link_addr_ch(self, n: usize) -> IN_LINK_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_LINK_ADDR_CH>::from_ptr(self.ptr.wrapping_add(940 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3ac..0x3b8 - Link list descriptor address configuration of RX channel %s"]
    #[inline(always)]
    pub fn in_link_addr_ch_iter(self) -> crate::ArrayIter<IN_LINK_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(940), 4, 3) }
    }
    #[doc = "0x3b8..0x3c4 - Link list descriptor address configuration of TX channel %s"]
    #[inline(always)]
    pub const fn out_link_addr_ch(self, n: usize) -> OUT_LINK_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <OUT_LINK_ADDR_CH>::from_ptr(self.ptr.wrapping_add(952 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3b8..0x3c4 - Link list descriptor address configuration of TX channel %s"]
    #[inline(always)]
    pub fn out_link_addr_ch_iter(self) -> crate::ArrayIter<OUT_LINK_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(952), 4, 3) }
    }
    #[doc = "0x3c4 - Accessible address space start address configuration register"]
    #[inline(always)]
    pub const fn intr_mem_start_addr(self) -> INTR_MEM_START_ADDR {
        unsafe { <INTR_MEM_START_ADDR>::from_ptr(self.ptr.wrapping_add(964).cast()) }
    }
    #[doc = "0x3c8 - Accessible address space end address configuration register"]
    #[inline(always)]
    pub const fn intr_mem_end_addr(self) -> INTR_MEM_END_ADDR {
        unsafe { <INTR_MEM_END_ADDR>::from_ptr(self.ptr.wrapping_add(968).cast()) }
    }
    #[doc = "0x3cc - TX arbitration timeout configuration register"]
    #[inline(always)]
    pub const fn arb_timeout_tx(self) -> ARB_TIMEOUT_TX {
        unsafe { <ARB_TIMEOUT_TX>::from_ptr(self.ptr.wrapping_add(972).cast()) }
    }
    #[doc = "0x3d0 - RX arbitration timeout configuration register"]
    #[inline(always)]
    pub const fn arb_timeout_rx(self) -> ARB_TIMEOUT_RX {
        unsafe { <ARB_TIMEOUT_RX>::from_ptr(self.ptr.wrapping_add(976).cast()) }
    }
    #[doc = "0x3d4 - TX weight arbitration enable register"]
    #[inline(always)]
    pub const fn weight_en_tx(self) -> WEIGHT_EN_TX {
        unsafe { <WEIGHT_EN_TX>::from_ptr(self.ptr.wrapping_add(980).cast()) }
    }
    #[doc = "0x3d8 - RX weight arbitration enable register"]
    #[inline(always)]
    pub const fn weight_en_rx(self) -> WEIGHT_EN_RX {
        unsafe { <WEIGHT_EN_RX>::from_ptr(self.ptr.wrapping_add(984).cast()) }
    }
    #[doc = "0x3dc - TX arbitration timeout configuration register"]
    #[inline(always)]
    pub const fn arb_timeout(self) -> ARB_TIMEOUT {
        unsafe { <ARB_TIMEOUT>::from_ptr(self.ptr.wrapping_add(988).cast()) }
    }
    #[doc = "0x400 - TX weight arbitration enable register"]
    #[inline(always)]
    pub const fn weight_en(self) -> WEIGHT_EN {
        unsafe { <WEIGHT_EN>::from_ptr(self.ptr.wrapping_add(1024).cast()) }
    }
    #[doc = "0x404 - Module clock force on register"]
    #[inline(always)]
    pub const fn module_clk_en(self) -> MODULE_CLK_EN {
        unsafe { <MODULE_CLK_EN>::from_ptr(self.ptr.wrapping_add(1028).cast()) }
    }
    #[doc = "0x408 - AHB response error status 0 register"]
    #[inline(always)]
    pub const fn ahbinf_resp_err_status0(self) -> AHBINF_RESP_ERR_STATUS0 {
        unsafe { <AHBINF_RESP_ERR_STATUS0>::from_ptr(self.ptr.wrapping_add(1032).cast()) }
    }
    #[doc = "0x40c - AHB response error status 1 register"]
    #[inline(always)]
    pub const fn ahbinf_resp_err_status1(self) -> AHBINF_RESP_ERR_STATUS1 {
        unsafe { <AHBINF_RESP_ERR_STATUS1>::from_ptr(self.ptr.wrapping_add(1036).cast()) }
    }
    #[doc = "0x410 - RX_done Inlink descriptor address of RX channel 0"]
    #[inline(always)]
    pub const fn in_done_des_addr_ch0(self) -> IN_DONE_DES_ADDR_CH0 {
        unsafe { <IN_DONE_DES_ADDR_CH0>::from_ptr(self.ptr.wrapping_add(1040).cast()) }
    }
    #[doc = "0x414 - TX done outlink descriptor address of TX channel 0"]
    #[inline(always)]
    pub const fn out_done_des_addr_ch0(self) -> OUT_DONE_DES_ADDR_CH0 {
        unsafe { <OUT_DONE_DES_ADDR_CH0>::from_ptr(self.ptr.wrapping_add(1044).cast()) }
    }
    #[doc = "0x418 - RX_done Inlink descriptor address of RX channel 1"]
    #[inline(always)]
    pub const fn in_done_des_addr_ch1(self) -> IN_DONE_DES_ADDR_CH1 {
        unsafe { <IN_DONE_DES_ADDR_CH1>::from_ptr(self.ptr.wrapping_add(1048).cast()) }
    }
    #[doc = "0x41c - TX done outlink descriptor address of TX channel 1"]
    #[inline(always)]
    pub const fn out_done_des_addr_ch1(self) -> OUT_DONE_DES_ADDR_CH1 {
        unsafe { <OUT_DONE_DES_ADDR_CH1>::from_ptr(self.ptr.wrapping_add(1052).cast()) }
    }
    #[doc = "0x420 - RX_done Inlink descriptor address of RX channel 2"]
    #[inline(always)]
    pub const fn in_done_des_addr_ch2(self) -> IN_DONE_DES_ADDR_CH2 {
        unsafe { <IN_DONE_DES_ADDR_CH2>::from_ptr(self.ptr.wrapping_add(1056).cast()) }
    }
    #[doc = "0x424 - TX done outlink descriptor address of TX channel 2"]
    #[inline(always)]
    pub const fn out_done_des_addr_ch2(self) -> OUT_DONE_DES_ADDR_CH2 {
        unsafe { <OUT_DONE_DES_ADDR_CH2>::from_ptr(self.ptr.wrapping_add(1060).cast()) }
    }
}
#[doc = "Cluster IN_INT_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?"]
pub use self::in_int_ch::IN_INT_CH;
#[doc = r"Cluster"]
#[doc = "Cluster IN_INT_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?"]
pub mod in_int_ch;
#[doc = "Cluster OUT_INT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?"]
pub use self::out_int_ch::OUT_INT_CH;
#[doc = r"Cluster"]
#[doc = "Cluster OUT_INT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?"]
pub mod out_int_ch;
#[doc = "only for test\n\nRead-write, reset value `0`. Fields: [`R`](ahb_test::R), [`W`](ahb_test::W)."]
pub type AHB_TEST = crate::Reg<ahb_test::AHB_TEST_SPEC>;
#[doc = "only for test"]
pub mod ahb_test;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](misc_conf::R), [`W`](misc_conf::W)."]
pub type MISC_CONF = crate::Reg<misc_conf::MISC_CONF_SPEC>;
#[doc = "reserved"]
pub mod misc_conf;
#[doc = "Version control register\n\nRead-write, reset value `0x0025_0220`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
#[doc = "Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PERI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PERI_CH?, OUT_PERI_SEL_CH?"]
pub use self::ch::CH;
#[doc = r"Cluster"]
#[doc = "Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PERI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PERI_CH?, OUT_PERI_SEL_CH?"]
pub mod ch;
#[doc = "This register is used to config ch%s crc initial data(max 32 bit)\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](out_crc_init_data_ch::R), [`W`](out_crc_init_data_ch::W)."]
pub type OUT_CRC_INIT_DATA_CH = crate::Reg<out_crc_init_data_ch::OUT_CRC_INIT_DATA_CH_SPEC>;
#[doc = "This register is used to config ch%s crc initial data(max 32 bit)"]
pub mod out_crc_init_data_ch;
#[doc = "This register is used to confiig tx ch%s crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc_width_ch::R), [`W`](tx_crc_width_ch::W)."]
pub type TX_CRC_WIDTH_CH = crate::Reg<tx_crc_width_ch::TX_CRC_WIDTH_CH_SPEC>;
#[doc = "This register is used to confiig tx ch%s crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32"]
pub mod tx_crc_width_ch;
#[doc = "This register is used to clear ch%s crc result\n\nRead-write, reset value `0`. Fields: [`R`](out_crc_clear_ch::R), [`W`](out_crc_clear_ch::W)."]
pub type OUT_CRC_CLEAR_CH = crate::Reg<out_crc_clear_ch::OUT_CRC_CLEAR_CH_SPEC>;
#[doc = "This register is used to clear ch%s crc result"]
pub mod out_crc_clear_ch;
#[doc = "This register is used to store ch%s crc result\n\nRead-only, reset value `0`. Fields: [`R`](out_crc_final_result_ch::R)."]
pub type OUT_CRC_FINAL_RESULT_CH =
    crate::Reg<out_crc_final_result_ch::OUT_CRC_FINAL_RESULT_CH_SPEC>;
#[doc = "This register is used to store ch%s crc result"]
pub mod out_crc_final_result_ch;
#[doc = "This resister is used to config ch%s crc en for every bit\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc_en_wr_data_ch::R), [`W`](tx_crc_en_wr_data_ch::W)."]
pub type TX_CRC_EN_WR_DATA_CH = crate::Reg<tx_crc_en_wr_data_ch::TX_CRC_EN_WR_DATA_CH_SPEC>;
#[doc = "This resister is used to config ch%s crc en for every bit"]
pub mod tx_crc_en_wr_data_ch;
#[doc = "This register is used to config ch%s crc en addr\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc_en_addr_ch::R), [`W`](tx_crc_en_addr_ch::W)."]
pub type TX_CRC_EN_ADDR_CH = crate::Reg<tx_crc_en_addr_ch::TX_CRC_EN_ADDR_CH_SPEC>;
#[doc = "This register is used to config ch%s crc en addr"]
pub mod tx_crc_en_addr_ch;
#[doc = "This register is used to config crc data_8bit en\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc_data_en_wr_data_ch::R), [`W`](tx_crc_data_en_wr_data_ch::W)."]
pub type TX_CRC_DATA_EN_WR_DATA_CH =
    crate::Reg<tx_crc_data_en_wr_data_ch::TX_CRC_DATA_EN_WR_DATA_CH_SPEC>;
#[doc = "This register is used to config crc data_8bit en"]
pub mod tx_crc_data_en_wr_data_ch;
#[doc = "This register is used to config addr of crc data_8bit en\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc_data_en_addr_ch::R), [`W`](tx_crc_data_en_addr_ch::W)."]
pub type TX_CRC_DATA_EN_ADDR_CH = crate::Reg<tx_crc_data_en_addr_ch::TX_CRC_DATA_EN_ADDR_CH_SPEC>;
#[doc = "This register is used to config addr of crc data_8bit en"]
pub mod tx_crc_data_en_addr_ch;
#[doc = "TX channel 0 arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](tx_ch_arb_weight_ch0::R), [`W`](tx_ch_arb_weight_ch0::W)."]
pub type TX_CH_ARB_WEIGHT_CH0 = crate::Reg<tx_ch_arb_weight_ch0::TX_CH_ARB_WEIGHT_CH0_SPEC>;
#[doc = "TX channel 0 arbitration weight configuration register"]
pub mod tx_ch_arb_weight_ch0;
#[doc = "TX channel 0 weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](tx_arb_weight_opt_dir_ch0::R), [`W`](tx_arb_weight_opt_dir_ch0::W)."]
pub type TX_ARB_WEIGHT_OPT_DIR_CH0 =
    crate::Reg<tx_arb_weight_opt_dir_ch0::TX_ARB_WEIGHT_OPT_DIR_CH0_SPEC>;
#[doc = "TX channel 0 weight arbitration optimization enable register"]
pub mod tx_arb_weight_opt_dir_ch0;
#[doc = "TX channel 1 arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](tx_ch_arb_weight_ch1::R), [`W`](tx_ch_arb_weight_ch1::W)."]
pub type TX_CH_ARB_WEIGHT_CH1 = crate::Reg<tx_ch_arb_weight_ch1::TX_CH_ARB_WEIGHT_CH1_SPEC>;
#[doc = "TX channel 1 arbitration weight configuration register"]
pub mod tx_ch_arb_weight_ch1;
#[doc = "TX channel 1 weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](tx_arb_weight_opt_dir_ch1::R), [`W`](tx_arb_weight_opt_dir_ch1::W)."]
pub type TX_ARB_WEIGHT_OPT_DIR_CH1 =
    crate::Reg<tx_arb_weight_opt_dir_ch1::TX_ARB_WEIGHT_OPT_DIR_CH1_SPEC>;
#[doc = "TX channel 1 weight arbitration optimization enable register"]
pub mod tx_arb_weight_opt_dir_ch1;
#[doc = "TX channel 2 arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](tx_ch_arb_weight_ch2::R), [`W`](tx_ch_arb_weight_ch2::W)."]
pub type TX_CH_ARB_WEIGHT_CH2 = crate::Reg<tx_ch_arb_weight_ch2::TX_CH_ARB_WEIGHT_CH2_SPEC>;
#[doc = "TX channel 2 arbitration weight configuration register"]
pub mod tx_ch_arb_weight_ch2;
#[doc = "TX channel 2 weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](tx_arb_weight_opt_dir_ch2::R), [`W`](tx_arb_weight_opt_dir_ch2::W)."]
pub type TX_ARB_WEIGHT_OPT_DIR_CH2 =
    crate::Reg<tx_arb_weight_opt_dir_ch2::TX_ARB_WEIGHT_OPT_DIR_CH2_SPEC>;
#[doc = "TX channel 2 weight arbitration optimization enable register"]
pub mod tx_arb_weight_opt_dir_ch2;
#[doc = "This register is used to config ch%s crc initial data(max 32 bit)\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](in_crc_init_data_ch::R), [`W`](in_crc_init_data_ch::W)."]
pub type IN_CRC_INIT_DATA_CH = crate::Reg<in_crc_init_data_ch::IN_CRC_INIT_DATA_CH_SPEC>;
#[doc = "This register is used to config ch%s crc initial data(max 32 bit)"]
pub mod in_crc_init_data_ch;
#[doc = "This register is used to confiig rx ch%s crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32\n\nRead-write, reset value `0`. Fields: [`R`](rx_crc_width_ch::R), [`W`](rx_crc_width_ch::W)."]
pub type RX_CRC_WIDTH_CH = crate::Reg<rx_crc_width_ch::RX_CRC_WIDTH_CH_SPEC>;
#[doc = "This register is used to confiig rx ch%s crc result width,2'b00 mean crc_width <=8bit,2'b01 8<crc_width<=16 ,2'b10 mean 16<crc_width <=24,2'b11 mean 24<crc_width<=32"]
pub mod rx_crc_width_ch;
#[doc = "This register is used to clear ch%s crc result\n\nRead-write, reset value `0`. Fields: [`R`](in_crc_clear_ch::R), [`W`](in_crc_clear_ch::W)."]
pub type IN_CRC_CLEAR_CH = crate::Reg<in_crc_clear_ch::IN_CRC_CLEAR_CH_SPEC>;
#[doc = "This register is used to clear ch%s crc result"]
pub mod in_crc_clear_ch;
#[doc = "This register is used to store ch%s crc result\n\nRead-only, reset value `0`. Fields: [`R`](in_crc_final_result_ch::R)."]
pub type IN_CRC_FINAL_RESULT_CH = crate::Reg<in_crc_final_result_ch::IN_CRC_FINAL_RESULT_CH_SPEC>;
#[doc = "This register is used to store ch%s crc result"]
pub mod in_crc_final_result_ch;
#[doc = "This resister is used to config ch%s crc en for every bit\n\nRead-write, reset value `0`. Fields: [`R`](rx_crc_en_wr_data_ch::R), [`W`](rx_crc_en_wr_data_ch::W)."]
pub type RX_CRC_EN_WR_DATA_CH = crate::Reg<rx_crc_en_wr_data_ch::RX_CRC_EN_WR_DATA_CH_SPEC>;
#[doc = "This resister is used to config ch%s crc en for every bit"]
pub mod rx_crc_en_wr_data_ch;
#[doc = "This register is used to config ch%s crc en addr\n\nRead-write, reset value `0`. Fields: [`R`](rx_crc_en_addr_ch::R), [`W`](rx_crc_en_addr_ch::W)."]
pub type RX_CRC_EN_ADDR_CH = crate::Reg<rx_crc_en_addr_ch::RX_CRC_EN_ADDR_CH_SPEC>;
#[doc = "This register is used to config ch%s crc en addr"]
pub mod rx_crc_en_addr_ch;
#[doc = "This register is used to config crc data_8bit en\n\nRead-write, reset value `0`. Fields: [`R`](rx_crc_data_en_wr_data_ch::R), [`W`](rx_crc_data_en_wr_data_ch::W)."]
pub type RX_CRC_DATA_EN_WR_DATA_CH =
    crate::Reg<rx_crc_data_en_wr_data_ch::RX_CRC_DATA_EN_WR_DATA_CH_SPEC>;
#[doc = "This register is used to config crc data_8bit en"]
pub mod rx_crc_data_en_wr_data_ch;
#[doc = "This register is used to config addr of crc data_8bit en\n\nRead-write, reset value `0`. Fields: [`R`](rx_crc_data_en_addr_ch::R), [`W`](rx_crc_data_en_addr_ch::W)."]
pub type RX_CRC_DATA_EN_ADDR_CH = crate::Reg<rx_crc_data_en_addr_ch::RX_CRC_DATA_EN_ADDR_CH_SPEC>;
#[doc = "This register is used to config addr of crc data_8bit en"]
pub mod rx_crc_data_en_addr_ch;
#[doc = "RX channel 0 arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rx_ch_arb_weight_ch0::R), [`W`](rx_ch_arb_weight_ch0::W)."]
pub type RX_CH_ARB_WEIGHT_CH0 = crate::Reg<rx_ch_arb_weight_ch0::RX_CH_ARB_WEIGHT_CH0_SPEC>;
#[doc = "RX channel 0 arbitration weight configuration register"]
pub mod rx_ch_arb_weight_ch0;
#[doc = "RX channel 0 weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](rx_arb_weight_opt_dir_ch0::R), [`W`](rx_arb_weight_opt_dir_ch0::W)."]
pub type RX_ARB_WEIGHT_OPT_DIR_CH0 =
    crate::Reg<rx_arb_weight_opt_dir_ch0::RX_ARB_WEIGHT_OPT_DIR_CH0_SPEC>;
#[doc = "RX channel 0 weight arbitration optimization enable register"]
pub mod rx_arb_weight_opt_dir_ch0;
#[doc = "RX channel 1 arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rx_ch_arb_weight_ch1::R), [`W`](rx_ch_arb_weight_ch1::W)."]
pub type RX_CH_ARB_WEIGHT_CH1 = crate::Reg<rx_ch_arb_weight_ch1::RX_CH_ARB_WEIGHT_CH1_SPEC>;
#[doc = "RX channel 1 arbitration weight configuration register"]
pub mod rx_ch_arb_weight_ch1;
#[doc = "RX channel 1 weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](rx_arb_weight_opt_dir_ch1::R), [`W`](rx_arb_weight_opt_dir_ch1::W)."]
pub type RX_ARB_WEIGHT_OPT_DIR_CH1 =
    crate::Reg<rx_arb_weight_opt_dir_ch1::RX_ARB_WEIGHT_OPT_DIR_CH1_SPEC>;
#[doc = "RX channel 1 weight arbitration optimization enable register"]
pub mod rx_arb_weight_opt_dir_ch1;
#[doc = "RX channel 2 arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rx_ch_arb_weight_ch2::R), [`W`](rx_ch_arb_weight_ch2::W)."]
pub type RX_CH_ARB_WEIGHT_CH2 = crate::Reg<rx_ch_arb_weight_ch2::RX_CH_ARB_WEIGHT_CH2_SPEC>;
#[doc = "RX channel 2 arbitration weight configuration register"]
pub mod rx_ch_arb_weight_ch2;
#[doc = "RX channel 2 weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](rx_arb_weight_opt_dir_ch2::R), [`W`](rx_arb_weight_opt_dir_ch2::W)."]
pub type RX_ARB_WEIGHT_OPT_DIR_CH2 =
    crate::Reg<rx_arb_weight_opt_dir_ch2::RX_ARB_WEIGHT_OPT_DIR_CH2_SPEC>;
#[doc = "RX channel 2 weight arbitration optimization enable register"]
pub mod rx_arb_weight_opt_dir_ch2;
#[doc = "Link list descriptor address configuration of RX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](in_link_addr_ch::R), [`W`](in_link_addr_ch::W)."]
pub type IN_LINK_ADDR_CH = crate::Reg<in_link_addr_ch::IN_LINK_ADDR_CH_SPEC>;
#[doc = "Link list descriptor address configuration of RX channel %s"]
pub mod in_link_addr_ch;
#[doc = "Link list descriptor address configuration of TX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](out_link_addr_ch::R), [`W`](out_link_addr_ch::W)."]
pub type OUT_LINK_ADDR_CH = crate::Reg<out_link_addr_ch::OUT_LINK_ADDR_CH_SPEC>;
#[doc = "Link list descriptor address configuration of TX channel %s"]
pub mod out_link_addr_ch;
#[doc = "Accessible address space start address configuration register\n\nRead-write, reset value `0`. Fields: [`R`](intr_mem_start_addr::R), [`W`](intr_mem_start_addr::W)."]
pub type INTR_MEM_START_ADDR = crate::Reg<intr_mem_start_addr::INTR_MEM_START_ADDR_SPEC>;
#[doc = "Accessible address space start address configuration register"]
pub mod intr_mem_start_addr;
#[doc = "Accessible address space end address configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](intr_mem_end_addr::R), [`W`](intr_mem_end_addr::W)."]
pub type INTR_MEM_END_ADDR = crate::Reg<intr_mem_end_addr::INTR_MEM_END_ADDR_SPEC>;
#[doc = "Accessible address space end address configuration register"]
pub mod intr_mem_end_addr;
#[doc = "TX arbitration timeout configuration register\n\nRead-write, reset value `0`. Fields: [`R`](arb_timeout_tx::R), [`W`](arb_timeout_tx::W)."]
pub type ARB_TIMEOUT_TX = crate::Reg<arb_timeout_tx::ARB_TIMEOUT_TX_SPEC>;
#[doc = "TX arbitration timeout configuration register"]
pub mod arb_timeout_tx;
#[doc = "RX arbitration timeout configuration register\n\nRead-write, reset value `0`. Fields: [`R`](arb_timeout_rx::R), [`W`](arb_timeout_rx::W)."]
pub type ARB_TIMEOUT_RX = crate::Reg<arb_timeout_rx::ARB_TIMEOUT_RX_SPEC>;
#[doc = "RX arbitration timeout configuration register"]
pub mod arb_timeout_rx;
#[doc = "TX weight arbitration enable register\n\nRead-write, reset value `0`. Fields: [`R`](weight_en_tx::R), [`W`](weight_en_tx::W)."]
pub type WEIGHT_EN_TX = crate::Reg<weight_en_tx::WEIGHT_EN_TX_SPEC>;
#[doc = "TX weight arbitration enable register"]
pub mod weight_en_tx;
#[doc = "RX weight arbitration enable register\n\nRead-write, reset value `0`. Fields: [`R`](weight_en_rx::R), [`W`](weight_en_rx::W)."]
pub type WEIGHT_EN_RX = crate::Reg<weight_en_rx::WEIGHT_EN_RX_SPEC>;
#[doc = "RX weight arbitration enable register"]
pub mod weight_en_rx;
#[doc = "TX arbitration timeout configuration register\n\nRead-write, reset value `0`. Fields: [`R`](arb_timeout::R), [`W`](arb_timeout::W)."]
pub type ARB_TIMEOUT = crate::Reg<arb_timeout::ARB_TIMEOUT_SPEC>;
#[doc = "TX arbitration timeout configuration register"]
pub mod arb_timeout;
#[doc = "TX weight arbitration enable register\n\nRead-write, reset value `0`. Fields: [`R`](weight_en::R), [`W`](weight_en::W)."]
pub type WEIGHT_EN = crate::Reg<weight_en::WEIGHT_EN_SPEC>;
#[doc = "TX weight arbitration enable register"]
pub mod weight_en;
#[doc = "Module clock force on register\n\nRead-write, reset value `0x7fff`. Fields: [`R`](module_clk_en::R), [`W`](module_clk_en::W)."]
pub type MODULE_CLK_EN = crate::Reg<module_clk_en::MODULE_CLK_EN_SPEC>;
#[doc = "Module clock force on register"]
pub mod module_clk_en;
#[doc = "AHB response error status 0 register\n\nRead-only, reset value `0`. Fields: [`R`](ahbinf_resp_err_status0::R)."]
pub type AHBINF_RESP_ERR_STATUS0 =
    crate::Reg<ahbinf_resp_err_status0::AHBINF_RESP_ERR_STATUS0_SPEC>;
#[doc = "AHB response error status 0 register"]
pub mod ahbinf_resp_err_status0;
#[doc = "AHB response error status 1 register\n\nRead-only, reset value `0x1e`. Fields: [`R`](ahbinf_resp_err_status1::R)."]
pub type AHBINF_RESP_ERR_STATUS1 =
    crate::Reg<ahbinf_resp_err_status1::AHBINF_RESP_ERR_STATUS1_SPEC>;
#[doc = "AHB response error status 1 register"]
pub mod ahbinf_resp_err_status1;
#[doc = "RX_done Inlink descriptor address of RX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_done_des_addr_ch0::R)."]
pub type IN_DONE_DES_ADDR_CH0 = crate::Reg<in_done_des_addr_ch0::IN_DONE_DES_ADDR_CH0_SPEC>;
#[doc = "RX_done Inlink descriptor address of RX channel 0"]
pub mod in_done_des_addr_ch0;
#[doc = "TX done outlink descriptor address of TX channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_done_des_addr_ch0::R)."]
pub type OUT_DONE_DES_ADDR_CH0 = crate::Reg<out_done_des_addr_ch0::OUT_DONE_DES_ADDR_CH0_SPEC>;
#[doc = "TX done outlink descriptor address of TX channel 0"]
pub mod out_done_des_addr_ch0;
#[doc = "RX_done Inlink descriptor address of RX channel 1\n\nRead-only, reset value `0`. Fields: [`R`](in_done_des_addr_ch1::R)."]
pub type IN_DONE_DES_ADDR_CH1 = crate::Reg<in_done_des_addr_ch1::IN_DONE_DES_ADDR_CH1_SPEC>;
#[doc = "RX_done Inlink descriptor address of RX channel 1"]
pub mod in_done_des_addr_ch1;
#[doc = "TX done outlink descriptor address of TX channel 1\n\nRead-only, reset value `0`. Fields: [`R`](out_done_des_addr_ch1::R)."]
pub type OUT_DONE_DES_ADDR_CH1 = crate::Reg<out_done_des_addr_ch1::OUT_DONE_DES_ADDR_CH1_SPEC>;
#[doc = "TX done outlink descriptor address of TX channel 1"]
pub mod out_done_des_addr_ch1;
#[doc = "RX_done Inlink descriptor address of RX channel 2\n\nRead-only, reset value `0`. Fields: [`R`](in_done_des_addr_ch2::R)."]
pub type IN_DONE_DES_ADDR_CH2 = crate::Reg<in_done_des_addr_ch2::IN_DONE_DES_ADDR_CH2_SPEC>;
#[doc = "RX_done Inlink descriptor address of RX channel 2"]
pub mod in_done_des_addr_ch2;
#[doc = "TX done outlink descriptor address of TX channel 2\n\nRead-only, reset value `0`. Fields: [`R`](out_done_des_addr_ch2::R)."]
pub type OUT_DONE_DES_ADDR_CH2 = crate::Reg<out_done_des_addr_ch2::OUT_DONE_DES_ADDR_CH2_SPEC>;
#[doc = "TX done outlink descriptor address of TX channel 2"]
pub mod out_done_des_addr_ch2;
