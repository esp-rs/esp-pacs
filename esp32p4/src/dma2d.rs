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
    #[doc = "0x00..0x10 - Configures the tx direction of channel %s"]
    #[inline(always)]
    pub const fn out_conf0_ch(self, n: usize) -> OUT_CONF0_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_CONF0_CH>::from_ptr(self.ptr.wrapping_add(0 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x10 - Configures the tx direction of channel %s"]
    #[inline(always)]
    pub fn out_conf0_ch_iter(self) -> crate::ArrayIter<OUT_CONF0_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 256, 4) }
    }
    #[doc = "0x04..0x14 - Raw interrupt status of TX channel %s"]
    #[inline(always)]
    pub const fn out_int_raw_ch(self, n: usize) -> OUT_INT_RAW_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_INT_RAW_CH>::from_ptr(self.ptr.wrapping_add(4 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x14 - Raw interrupt status of TX channel %s"]
    #[inline(always)]
    pub fn out_int_raw_ch_iter(self) -> crate::ArrayIter<OUT_INT_RAW_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 256, 4) }
    }
    #[doc = "0x08..0x18 - Interrupt enable bits of TX channel %s"]
    #[inline(always)]
    pub const fn out_int_ena_ch(self, n: usize) -> OUT_INT_ENA_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_INT_ENA_CH>::from_ptr(self.ptr.wrapping_add(8 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x18 - Interrupt enable bits of TX channel %s"]
    #[inline(always)]
    pub fn out_int_ena_ch_iter(self) -> crate::ArrayIter<OUT_INT_ENA_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8), 256, 4) }
    }
    #[doc = "0x0c..0x1c - Masked interrupt status of TX channel %s"]
    #[inline(always)]
    pub const fn out_int_st_ch(self, n: usize) -> OUT_INT_ST_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_INT_ST_CH>::from_ptr(self.ptr.wrapping_add(12 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x1c - Masked interrupt status of TX channel %s"]
    #[inline(always)]
    pub fn out_int_st_ch_iter(self) -> crate::ArrayIter<OUT_INT_ST_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(12), 256, 4) }
    }
    #[doc = "0x10..0x20 - Interrupt clear bits of TX channel %s"]
    #[inline(always)]
    pub const fn out_int_clr_ch(self, n: usize) -> OUT_INT_CLR_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_INT_CLR_CH>::from_ptr(self.ptr.wrapping_add(16 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x20 - Interrupt clear bits of TX channel %s"]
    #[inline(always)]
    pub fn out_int_clr_ch_iter(self) -> crate::ArrayIter<OUT_INT_CLR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(16), 256, 4) }
    }
    #[doc = "0x14..0x24 - Represents the status of the tx fifo of channel %s"]
    #[inline(always)]
    pub const fn outfifo_status_ch(self, n: usize) -> OUTFIFO_STATUS_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUTFIFO_STATUS_CH>::from_ptr(self.ptr.wrapping_add(20 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x14..0x24 - Represents the status of the tx fifo of channel %s"]
    #[inline(always)]
    pub fn outfifo_status_ch_iter(self) -> crate::ArrayIter<OUTFIFO_STATUS_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(20), 256, 4) }
    }
    #[doc = "0x18..0x28 - Configures the tx fifo of channel %s"]
    #[inline(always)]
    pub const fn out_push_ch(self, n: usize) -> OUT_PUSH_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_PUSH_CH>::from_ptr(self.ptr.wrapping_add(24 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x18..0x28 - Configures the tx fifo of channel %s"]
    #[inline(always)]
    pub fn out_push_ch_iter(self) -> crate::ArrayIter<OUT_PUSH_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(24), 256, 4) }
    }
    #[doc = "0x1c..0x2c - Configures the tx descriptor operations of channel %s"]
    #[inline(always)]
    pub const fn out_link_conf_ch(self, n: usize) -> OUT_LINK_CONF_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_LINK_CONF_CH>::from_ptr(self.ptr.wrapping_add(28 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1c..0x2c - Configures the tx descriptor operations of channel %s"]
    #[inline(always)]
    pub fn out_link_conf_ch_iter(self) -> crate::ArrayIter<OUT_LINK_CONF_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(28), 256, 4) }
    }
    #[doc = "0x20..0x30 - Configures the tx descriptor address of channel %s"]
    #[inline(always)]
    pub const fn out_link_addr_ch(self, n: usize) -> OUT_LINK_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_LINK_ADDR_CH>::from_ptr(self.ptr.wrapping_add(32 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x20..0x30 - Configures the tx descriptor address of channel %s"]
    #[inline(always)]
    pub fn out_link_addr_ch_iter(self) -> crate::ArrayIter<OUT_LINK_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(32), 256, 4) }
    }
    #[doc = "0x24..0x34 - Represents the working status of the tx descriptor of channel %s"]
    #[inline(always)]
    pub const fn out_state_ch(self, n: usize) -> OUT_STATE_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_STATE_CH>::from_ptr(self.ptr.wrapping_add(36 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x24..0x34 - Represents the working status of the tx descriptor of channel %s"]
    #[inline(always)]
    pub fn out_state_ch_iter(self) -> crate::ArrayIter<OUT_STATE_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(36), 256, 4) }
    }
    #[doc = "0x28..0x38 - Represents the address associated with the outlink descriptor of channel %s"]
    #[inline(always)]
    pub const fn out_eof_des_addr_ch(self, n: usize) -> OUT_EOF_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_EOF_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(40 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x28..0x38 - Represents the address associated with the outlink descriptor of channel %s"]
    #[inline(always)]
    pub fn out_eof_des_addr_ch_iter(self) -> crate::ArrayIter<OUT_EOF_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(40), 256, 4) }
    }
    #[doc = "0x2c..0x3c - Represents the address associated with the outlink descriptor of channel %s"]
    #[inline(always)]
    pub const fn out_dscr_ch(self, n: usize) -> OUT_DSCR_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_DSCR_CH>::from_ptr(self.ptr.wrapping_add(44 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x2c..0x3c - Represents the address associated with the outlink descriptor of channel %s"]
    #[inline(always)]
    pub fn out_dscr_ch_iter(self) -> crate::ArrayIter<OUT_DSCR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(44), 256, 4) }
    }
    #[doc = "0x30..0x40 - Represents the address associated with the outlink descriptor of channel %s"]
    #[inline(always)]
    pub const fn out_dscr_bf0_ch(self, n: usize) -> OUT_DSCR_BF0_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_DSCR_BF0_CH>::from_ptr(self.ptr.wrapping_add(48 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x40 - Represents the address associated with the outlink descriptor of channel %s"]
    #[inline(always)]
    pub fn out_dscr_bf0_ch_iter(self) -> crate::ArrayIter<OUT_DSCR_BF0_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 256, 4) }
    }
    #[doc = "0x34..0x44 - Represents the address associated with the outlink descriptor of channel %s"]
    #[inline(always)]
    pub const fn out_dscr_bf1_ch(self, n: usize) -> OUT_DSCR_BF1_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_DSCR_BF1_CH>::from_ptr(self.ptr.wrapping_add(52 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x34..0x44 - Represents the address associated with the outlink descriptor of channel %s"]
    #[inline(always)]
    pub fn out_dscr_bf1_ch_iter(self) -> crate::ArrayIter<OUT_DSCR_BF1_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(52), 256, 4) }
    }
    #[doc = "0x38..0x48 - Configures the tx peripheral of channel %s"]
    #[inline(always)]
    pub const fn out_peri_sel_ch(self, n: usize) -> OUT_PERI_SEL_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_PERI_SEL_CH>::from_ptr(self.ptr.wrapping_add(56 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x38..0x48 - Configures the tx peripheral of channel %s"]
    #[inline(always)]
    pub fn out_peri_sel_ch_iter(self) -> crate::ArrayIter<OUT_PERI_SEL_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(56), 256, 4) }
    }
    #[doc = "0x3c..0x4c - Configures the tx arbiter of channel %s"]
    #[inline(always)]
    pub const fn out_arb_ch(self, n: usize) -> OUT_ARB_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_ARB_CH>::from_ptr(self.ptr.wrapping_add(60 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3c..0x4c - Configures the tx arbiter of channel %s"]
    #[inline(always)]
    pub fn out_arb_ch_iter(self) -> crate::ArrayIter<OUT_ARB_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(60), 256, 4) }
    }
    #[doc = "0x40..0x50 - Represents the status of the tx reorder module of channel %s"]
    #[inline(always)]
    pub const fn out_ro_status_ch(self, n: usize) -> OUT_RO_STATUS_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_RO_STATUS_CH>::from_ptr(self.ptr.wrapping_add(64 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x50 - Represents the status of the tx reorder module of channel %s"]
    #[inline(always)]
    pub fn out_ro_status_ch_iter(self) -> crate::ArrayIter<OUT_RO_STATUS_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(64), 256, 4) }
    }
    #[doc = "0x44 - Configures the tx reorder memory of channel 0"]
    #[inline(always)]
    pub const fn out_ro_pd_conf_ch0(self) -> OUT_RO_PD_CONF_CH0 {
        unsafe { <OUT_RO_PD_CONF_CH0>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48..0x58 - Configures the tx color convert of channel %s"]
    #[inline(always)]
    pub const fn out_color_convert_ch(self, n: usize) -> OUT_COLOR_CONVERT_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_COLOR_CONVERT_CH>::from_ptr(self.ptr.wrapping_add(72 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x48..0x58 - Configures the tx color convert of channel %s"]
    #[inline(always)]
    pub fn out_color_convert_ch_iter(self) -> crate::ArrayIter<OUT_COLOR_CONVERT_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(72), 256, 4) }
    }
    #[doc = "0x4c..0x5c - Configures the tx scramble of channel %s"]
    #[inline(always)]
    pub const fn out_scramble_ch(self, n: usize) -> OUT_SCRAMBLE_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_SCRAMBLE_CH>::from_ptr(self.ptr.wrapping_add(76 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x4c..0x5c - Configures the tx scramble of channel %s"]
    #[inline(always)]
    pub fn out_scramble_ch_iter(self) -> crate::ArrayIter<OUT_SCRAMBLE_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(76), 256, 4) }
    }
    #[doc = "0x50..0x60 - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub const fn out_color_param0_ch(self, n: usize) -> OUT_COLOR_PARAM0_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_COLOR_PARAM0_CH>::from_ptr(self.ptr.wrapping_add(80 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x50..0x60 - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub fn out_color_param0_ch_iter(self) -> crate::ArrayIter<OUT_COLOR_PARAM0_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(80), 256, 4) }
    }
    #[doc = "0x54..0x64 - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub const fn out_color_param1_ch(self, n: usize) -> OUT_COLOR_PARAM1_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_COLOR_PARAM1_CH>::from_ptr(self.ptr.wrapping_add(84 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x54..0x64 - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub fn out_color_param1_ch_iter(self) -> crate::ArrayIter<OUT_COLOR_PARAM1_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(84), 256, 4) }
    }
    #[doc = "0x58..0x68 - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub const fn out_color_param2_ch(self, n: usize) -> OUT_COLOR_PARAM2_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_COLOR_PARAM2_CH>::from_ptr(self.ptr.wrapping_add(88 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x68 - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub fn out_color_param2_ch_iter(self) -> crate::ArrayIter<OUT_COLOR_PARAM2_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 256, 4) }
    }
    #[doc = "0x5c..0x6c - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub const fn out_color_param3_ch(self, n: usize) -> OUT_COLOR_PARAM3_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_COLOR_PARAM3_CH>::from_ptr(self.ptr.wrapping_add(92 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5c..0x6c - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub fn out_color_param3_ch_iter(self) -> crate::ArrayIter<OUT_COLOR_PARAM3_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(92), 256, 4) }
    }
    #[doc = "0x60..0x70 - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub const fn out_color_param4_ch(self, n: usize) -> OUT_COLOR_PARAM4_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_COLOR_PARAM4_CH>::from_ptr(self.ptr.wrapping_add(96 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x70 - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub fn out_color_param4_ch_iter(self) -> crate::ArrayIter<OUT_COLOR_PARAM4_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 256, 4) }
    }
    #[doc = "0x64..0x74 - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub const fn out_color_param5_ch(self, n: usize) -> OUT_COLOR_PARAM5_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_COLOR_PARAM5_CH>::from_ptr(self.ptr.wrapping_add(100 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x64..0x74 - Configures the tx color convert parameter of channel %s"]
    #[inline(always)]
    pub fn out_color_param5_ch_iter(self) -> crate::ArrayIter<OUT_COLOR_PARAM5_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(100), 256, 4) }
    }
    #[doc = "0x68..0x78 - Configures the tx etm of channel %s"]
    #[inline(always)]
    pub const fn out_etm_conf_ch(self, n: usize) -> OUT_ETM_CONF_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_ETM_CONF_CH>::from_ptr(self.ptr.wrapping_add(104 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x68..0x78 - Configures the tx etm of channel %s"]
    #[inline(always)]
    pub fn out_etm_conf_ch_iter(self) -> crate::ArrayIter<OUT_ETM_CONF_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(104), 256, 4) }
    }
    #[doc = "0x6c..0x7c - Configures the tx block size in dscr port mode"]
    #[inline(always)]
    pub const fn out_dscr_port_blk_ch(self, n: usize) -> OUT_DSCR_PORT_BLK_CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <OUT_DSCR_PORT_BLK_CH>::from_ptr(self.ptr.wrapping_add(108 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x6c..0x7c - Configures the tx block size in dscr port mode"]
    #[inline(always)]
    pub fn out_dscr_port_blk_ch_iter(self) -> crate::ArrayIter<OUT_DSCR_PORT_BLK_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(108), 256, 4) }
    }
    #[doc = "0x500..0x50c - Configures the rx direction of channel %s"]
    #[inline(always)]
    pub const fn in_conf0_ch(self, n: usize) -> IN_CONF0_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_CONF0_CH>::from_ptr(self.ptr.wrapping_add(1280 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x500..0x50c - Configures the rx direction of channel %s"]
    #[inline(always)]
    pub fn in_conf0_ch_iter(self) -> crate::ArrayIter<IN_CONF0_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1280), 256, 3) }
    }
    #[doc = "0x504..0x510 - Raw interrupt status of RX channel %s"]
    #[inline(always)]
    pub const fn in_int_raw_ch(self, n: usize) -> IN_INT_RAW_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_INT_RAW_CH>::from_ptr(self.ptr.wrapping_add(1284 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x504..0x510 - Raw interrupt status of RX channel %s"]
    #[inline(always)]
    pub fn in_int_raw_ch_iter(self) -> crate::ArrayIter<IN_INT_RAW_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1284), 256, 3) }
    }
    #[doc = "0x508..0x514 - Interrupt enable bits of RX channel %s"]
    #[inline(always)]
    pub const fn in_int_ena_ch(self, n: usize) -> IN_INT_ENA_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_INT_ENA_CH>::from_ptr(self.ptr.wrapping_add(1288 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x508..0x514 - Interrupt enable bits of RX channel %s"]
    #[inline(always)]
    pub fn in_int_ena_ch_iter(self) -> crate::ArrayIter<IN_INT_ENA_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1288), 256, 3) }
    }
    #[doc = "0x50c..0x518 - Masked interrupt status of RX channel %s"]
    #[inline(always)]
    pub const fn in_int_st_ch(self, n: usize) -> IN_INT_ST_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_INT_ST_CH>::from_ptr(self.ptr.wrapping_add(1292 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x50c..0x518 - Masked interrupt status of RX channel %s"]
    #[inline(always)]
    pub fn in_int_st_ch_iter(self) -> crate::ArrayIter<IN_INT_ST_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1292), 256, 3) }
    }
    #[doc = "0x510..0x51c - Interrupt clear bits of RX channel %s"]
    #[inline(always)]
    pub const fn in_int_clr_ch(self, n: usize) -> IN_INT_CLR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_INT_CLR_CH>::from_ptr(self.ptr.wrapping_add(1296 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x510..0x51c - Interrupt clear bits of RX channel %s"]
    #[inline(always)]
    pub fn in_int_clr_ch_iter(self) -> crate::ArrayIter<IN_INT_CLR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1296), 256, 3) }
    }
    #[doc = "0x514..0x520 - Represents the status of the rx fifo of channel %s"]
    #[inline(always)]
    pub const fn infifo_status_ch(self, n: usize) -> INFIFO_STATUS_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <INFIFO_STATUS_CH>::from_ptr(self.ptr.wrapping_add(1300 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x514..0x520 - Represents the status of the rx fifo of channel %s"]
    #[inline(always)]
    pub fn infifo_status_ch_iter(self) -> crate::ArrayIter<INFIFO_STATUS_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1300), 256, 3) }
    }
    #[doc = "0x518..0x524 - Configures the rx fifo of channel %s"]
    #[inline(always)]
    pub const fn in_pop_ch(self, n: usize) -> IN_POP_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_POP_CH>::from_ptr(self.ptr.wrapping_add(1304 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x518..0x524 - Configures the rx fifo of channel %s"]
    #[inline(always)]
    pub fn in_pop_ch_iter(self) -> crate::ArrayIter<IN_POP_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1304), 256, 3) }
    }
    #[doc = "0x51c..0x528 - Configures the rx descriptor operations of channel %s"]
    #[inline(always)]
    pub const fn in_link_conf_ch(self, n: usize) -> IN_LINK_CONF_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_LINK_CONF_CH>::from_ptr(self.ptr.wrapping_add(1308 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x51c..0x528 - Configures the rx descriptor operations of channel %s"]
    #[inline(always)]
    pub fn in_link_conf_ch_iter(self) -> crate::ArrayIter<IN_LINK_CONF_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1308), 256, 3) }
    }
    #[doc = "0x520..0x52c - Configures the rx descriptor address of channel %s"]
    #[inline(always)]
    pub const fn in_link_addr_ch(self, n: usize) -> IN_LINK_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_LINK_ADDR_CH>::from_ptr(self.ptr.wrapping_add(1312 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x520..0x52c - Configures the rx descriptor address of channel %s"]
    #[inline(always)]
    pub fn in_link_addr_ch_iter(self) -> crate::ArrayIter<IN_LINK_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1312), 256, 3) }
    }
    #[doc = "0x524..0x530 - Represents the working status of the rx descriptor of channel %s"]
    #[inline(always)]
    pub const fn in_state_ch(self, n: usize) -> IN_STATE_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_STATE_CH>::from_ptr(self.ptr.wrapping_add(1316 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x524..0x530 - Represents the working status of the rx descriptor of channel %s"]
    #[inline(always)]
    pub fn in_state_ch_iter(self) -> crate::ArrayIter<IN_STATE_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1316), 256, 3) }
    }
    #[doc = "0x528..0x534 - Represents the address associated with the inlink descriptor of channel %s"]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr_ch(self, n: usize) -> IN_SUC_EOF_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_SUC_EOF_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(1320 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x528..0x534 - Represents the address associated with the inlink descriptor of channel %s"]
    #[inline(always)]
    pub fn in_suc_eof_des_addr_ch_iter(self) -> crate::ArrayIter<IN_SUC_EOF_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1320), 256, 3) }
    }
    #[doc = "0x52c..0x538 - Represents the address associated with the inlink descriptor of channel %s"]
    #[inline(always)]
    pub const fn in_err_eof_des_addr_ch(self, n: usize) -> IN_ERR_EOF_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_ERR_EOF_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(1324 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x52c..0x538 - Represents the address associated with the inlink descriptor of channel %s"]
    #[inline(always)]
    pub fn in_err_eof_des_addr_ch_iter(self) -> crate::ArrayIter<IN_ERR_EOF_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1324), 256, 3) }
    }
    #[doc = "0x530..0x53c - Represents the address associated with the inlink descriptor of channel %s"]
    #[inline(always)]
    pub const fn in_dscr_ch(self, n: usize) -> IN_DSCR_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_DSCR_CH>::from_ptr(self.ptr.wrapping_add(1328 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x530..0x53c - Represents the address associated with the inlink descriptor of channel %s"]
    #[inline(always)]
    pub fn in_dscr_ch_iter(self) -> crate::ArrayIter<IN_DSCR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1328), 256, 3) }
    }
    #[doc = "0x534..0x540 - Represents the address associated with the inlink descriptor of channel %s"]
    #[inline(always)]
    pub const fn in_dscr_bf0_ch(self, n: usize) -> IN_DSCR_BF0_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_DSCR_BF0_CH>::from_ptr(self.ptr.wrapping_add(1332 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x534..0x540 - Represents the address associated with the inlink descriptor of channel %s"]
    #[inline(always)]
    pub fn in_dscr_bf0_ch_iter(self) -> crate::ArrayIter<IN_DSCR_BF0_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1332), 256, 3) }
    }
    #[doc = "0x538..0x544 - Represents the address associated with the inlink descriptor of channel %s"]
    #[inline(always)]
    pub const fn in_dscr_bf1_ch(self, n: usize) -> IN_DSCR_BF1_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_DSCR_BF1_CH>::from_ptr(self.ptr.wrapping_add(1336 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x538..0x544 - Represents the address associated with the inlink descriptor of channel %s"]
    #[inline(always)]
    pub fn in_dscr_bf1_ch_iter(self) -> crate::ArrayIter<IN_DSCR_BF1_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1336), 256, 3) }
    }
    #[doc = "0x53c..0x548 - Configures the rx peripheral of channel %s"]
    #[inline(always)]
    pub const fn in_peri_sel_ch(self, n: usize) -> IN_PERI_SEL_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_PERI_SEL_CH>::from_ptr(self.ptr.wrapping_add(1340 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x53c..0x548 - Configures the rx peripheral of channel %s"]
    #[inline(always)]
    pub fn in_peri_sel_ch_iter(self) -> crate::ArrayIter<IN_PERI_SEL_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1340), 256, 3) }
    }
    #[doc = "0x540..0x54c - Configures the rx arbiter of channel %s"]
    #[inline(always)]
    pub const fn in_arb_ch(self, n: usize) -> IN_ARB_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_ARB_CH>::from_ptr(self.ptr.wrapping_add(1344 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x540..0x54c - Configures the rx arbiter of channel %s"]
    #[inline(always)]
    pub fn in_arb_ch_iter(self) -> crate::ArrayIter<IN_ARB_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1344), 256, 3) }
    }
    #[doc = "0x544..0x550 - Represents the status of the rx reorder module of channel %s"]
    #[inline(always)]
    pub const fn in_ro_status_ch(self, n: usize) -> IN_RO_STATUS_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_RO_STATUS_CH>::from_ptr(self.ptr.wrapping_add(1348 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x544..0x550 - Represents the status of the rx reorder module of channel %s"]
    #[inline(always)]
    pub fn in_ro_status_ch_iter(self) -> crate::ArrayIter<IN_RO_STATUS_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1348), 256, 3) }
    }
    #[doc = "0x548 - Configures the rx reorder memory of channel 0"]
    #[inline(always)]
    pub const fn in_ro_pd_conf_ch0(self) -> IN_RO_PD_CONF_CH0 {
        unsafe { <IN_RO_PD_CONF_CH0>::from_ptr(self.ptr.wrapping_add(1352).cast()) }
    }
    #[doc = "0x54c - Configures the Rx color convert of channel 0"]
    #[inline(always)]
    pub const fn in_color_convert_ch0(self) -> IN_COLOR_CONVERT_CH0 {
        unsafe { <IN_COLOR_CONVERT_CH0>::from_ptr(self.ptr.wrapping_add(1356).cast()) }
    }
    #[doc = "0x550 - Configures the rx scramble of channel 0"]
    #[inline(always)]
    pub const fn in_scramble_ch0(self) -> IN_SCRAMBLE_CH0 {
        unsafe { <IN_SCRAMBLE_CH0>::from_ptr(self.ptr.wrapping_add(1360).cast()) }
    }
    #[doc = "0x554 - Configures the rx color convert parameter of channel 0"]
    #[inline(always)]
    pub const fn in_color_param0_ch0(self) -> IN_COLOR_PARAM0_CH0 {
        unsafe { <IN_COLOR_PARAM0_CH0>::from_ptr(self.ptr.wrapping_add(1364).cast()) }
    }
    #[doc = "0x558 - Configures the rx color convert parameter of channel 0"]
    #[inline(always)]
    pub const fn in_color_param1_ch0(self) -> IN_COLOR_PARAM1_CH0 {
        unsafe { <IN_COLOR_PARAM1_CH0>::from_ptr(self.ptr.wrapping_add(1368).cast()) }
    }
    #[doc = "0x55c - Configures the rx color convert parameter of channel 0"]
    #[inline(always)]
    pub const fn in_color_param2_ch0(self) -> IN_COLOR_PARAM2_CH0 {
        unsafe { <IN_COLOR_PARAM2_CH0>::from_ptr(self.ptr.wrapping_add(1372).cast()) }
    }
    #[doc = "0x560 - Configures the rx color convert parameter of channel 0"]
    #[inline(always)]
    pub const fn in_color_param3_ch0(self) -> IN_COLOR_PARAM3_CH0 {
        unsafe { <IN_COLOR_PARAM3_CH0>::from_ptr(self.ptr.wrapping_add(1376).cast()) }
    }
    #[doc = "0x564 - Configures the rx color convert parameter of channel 0"]
    #[inline(always)]
    pub const fn in_color_param4_ch0(self) -> IN_COLOR_PARAM4_CH0 {
        unsafe { <IN_COLOR_PARAM4_CH0>::from_ptr(self.ptr.wrapping_add(1380).cast()) }
    }
    #[doc = "0x568 - Configures the rx color convert parameter of channel 0"]
    #[inline(always)]
    pub const fn in_color_param5_ch0(self) -> IN_COLOR_PARAM5_CH0 {
        unsafe { <IN_COLOR_PARAM5_CH0>::from_ptr(self.ptr.wrapping_add(1384).cast()) }
    }
    #[doc = "0x56c..0x578 - Configures the rx etm of channel %s"]
    #[inline(always)]
    pub const fn in_etm_conf_ch(self, n: usize) -> IN_ETM_CONF_CH {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <IN_ETM_CONF_CH>::from_ptr(self.ptr.wrapping_add(1388 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x56c..0x578 - Configures the rx etm of channel %s"]
    #[inline(always)]
    pub fn in_etm_conf_ch_iter(self) -> crate::ArrayIter<IN_ETM_CONF_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1388), 256, 3) }
    }
    #[doc = "0xa00 - Represents the status of th axi bus"]
    #[inline(always)]
    pub const fn axi_err(self) -> AXI_ERR {
        unsafe { <AXI_ERR>::from_ptr(self.ptr.wrapping_add(2560).cast()) }
    }
    #[doc = "0xa04 - Configures the reset of axi"]
    #[inline(always)]
    pub const fn rst_conf(self) -> RST_CONF {
        unsafe { <RST_CONF>::from_ptr(self.ptr.wrapping_add(2564).cast()) }
    }
    #[doc = "0xa08 - The start address of accessible address space."]
    #[inline(always)]
    pub const fn intr_mem_start_addr(self) -> INTR_MEM_START_ADDR {
        unsafe { <INTR_MEM_START_ADDR>::from_ptr(self.ptr.wrapping_add(2568).cast()) }
    }
    #[doc = "0xa0c - The end address of accessible address space."]
    #[inline(always)]
    pub const fn intr_mem_end_addr(self) -> INTR_MEM_END_ADDR {
        unsafe { <INTR_MEM_END_ADDR>::from_ptr(self.ptr.wrapping_add(2572).cast()) }
    }
    #[doc = "0xa10 - The start address of accessible address space."]
    #[inline(always)]
    pub const fn extr_mem_start_addr(self) -> EXTR_MEM_START_ADDR {
        unsafe { <EXTR_MEM_START_ADDR>::from_ptr(self.ptr.wrapping_add(2576).cast()) }
    }
    #[doc = "0xa14 - The end address of accessible address space."]
    #[inline(always)]
    pub const fn extr_mem_end_addr(self) -> EXTR_MEM_END_ADDR {
        unsafe { <EXTR_MEM_END_ADDR>::from_ptr(self.ptr.wrapping_add(2580).cast()) }
    }
    #[doc = "0xa18 - Configures the tx arbiter"]
    #[inline(always)]
    pub const fn out_arb_config(self) -> OUT_ARB_CONFIG {
        unsafe { <OUT_ARB_CONFIG>::from_ptr(self.ptr.wrapping_add(2584).cast()) }
    }
    #[doc = "0xa1c - Configures the rx arbiter"]
    #[inline(always)]
    pub const fn in_arb_config(self) -> IN_ARB_CONFIG {
        unsafe { <IN_ARB_CONFIG>::from_ptr(self.ptr.wrapping_add(2588).cast()) }
    }
    #[doc = "0xa20 - reserved"]
    #[inline(always)]
    pub const fn rdn_result(self) -> RDN_RESULT {
        unsafe { <RDN_RESULT>::from_ptr(self.ptr.wrapping_add(2592).cast()) }
    }
    #[doc = "0xa24 - reserved"]
    #[inline(always)]
    pub const fn rdn_eco_high(self) -> RDN_ECO_HIGH {
        unsafe { <RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(2596).cast()) }
    }
    #[doc = "0xa28 - reserved"]
    #[inline(always)]
    pub const fn rdn_eco_low(self) -> RDN_ECO_LOW {
        unsafe { <RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(2600).cast()) }
    }
    #[doc = "0xa2c - register version."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(2604).cast()) }
    }
}
#[doc = "Configures the tx direction of channel %s\n\nRead-write, reset value `0x02`. Fields: [`R`](out_conf0_ch::R), [`W`](out_conf0_ch::W)."]
pub type OUT_CONF0_CH = crate::Reg<out_conf0_ch::OUT_CONF0_CH_SPEC>;
#[doc = "Configures the tx direction of channel %s"]
pub mod out_conf0_ch;
#[doc = "Raw interrupt status of TX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](out_int_raw_ch::R), [`W`](out_int_raw_ch::W)."]
pub type OUT_INT_RAW_CH = crate::Reg<out_int_raw_ch::OUT_INT_RAW_CH_SPEC>;
#[doc = "Raw interrupt status of TX channel %s"]
pub mod out_int_raw_ch;
#[doc = "Interrupt enable bits of TX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](out_int_ena_ch::R), [`W`](out_int_ena_ch::W)."]
pub type OUT_INT_ENA_CH = crate::Reg<out_int_ena_ch::OUT_INT_ENA_CH_SPEC>;
#[doc = "Interrupt enable bits of TX channel %s"]
pub mod out_int_ena_ch;
#[doc = "Masked interrupt status of TX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](out_int_st_ch::R)."]
pub type OUT_INT_ST_CH = crate::Reg<out_int_st_ch::OUT_INT_ST_CH_SPEC>;
#[doc = "Masked interrupt status of TX channel %s"]
pub mod out_int_st_ch;
#[doc = "Interrupt clear bits of TX channel %s\n\nWrite-only, reset value `0`. Fields: [`W`](out_int_clr_ch::W)."]
pub type OUT_INT_CLR_CH = crate::Reg<out_int_clr_ch::OUT_INT_CLR_CH_SPEC>;
#[doc = "Interrupt clear bits of TX channel %s"]
pub mod out_int_clr_ch;
#[doc = "Represents the status of the tx fifo of channel %s\n\nRead-only, reset value `0x0081_7f82`. Fields: [`R`](outfifo_status_ch::R)."]
pub type OUTFIFO_STATUS_CH = crate::Reg<outfifo_status_ch::OUTFIFO_STATUS_CH_SPEC>;
#[doc = "Represents the status of the tx fifo of channel %s"]
pub mod outfifo_status_ch;
#[doc = "Configures the tx fifo of channel %s\n\nRead-write, reset value `0`. Fields: [`R`](out_push_ch::R), [`W`](out_push_ch::W)."]
pub type OUT_PUSH_CH = crate::Reg<out_push_ch::OUT_PUSH_CH_SPEC>;
#[doc = "Configures the tx fifo of channel %s"]
pub mod out_push_ch;
#[doc = "Configures the tx descriptor operations of channel %s\n\nRead-write, reset value `0x0080_0000`. Fields: [`R`](out_link_conf_ch::R), [`W`](out_link_conf_ch::W)."]
pub type OUT_LINK_CONF_CH = crate::Reg<out_link_conf_ch::OUT_LINK_CONF_CH_SPEC>;
#[doc = "Configures the tx descriptor operations of channel %s"]
pub mod out_link_conf_ch;
#[doc = "Configures the tx descriptor address of channel %s\n\nRead-write, reset value `0`. Fields: [`R`](out_link_addr_ch::R), [`W`](out_link_addr_ch::W)."]
pub type OUT_LINK_ADDR_CH = crate::Reg<out_link_addr_ch::OUT_LINK_ADDR_CH_SPEC>;
#[doc = "Configures the tx descriptor address of channel %s"]
pub mod out_link_addr_ch;
#[doc = "Represents the working status of the tx descriptor of channel %s\n\nRead-only, reset value `0x0100_0000`. Fields: [`R`](out_state_ch::R)."]
pub type OUT_STATE_CH = crate::Reg<out_state_ch::OUT_STATE_CH_SPEC>;
#[doc = "Represents the working status of the tx descriptor of channel %s"]
pub mod out_state_ch;
#[doc = "Represents the address associated with the outlink descriptor of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_des_addr_ch::R)."]
pub type OUT_EOF_DES_ADDR_CH = crate::Reg<out_eof_des_addr_ch::OUT_EOF_DES_ADDR_CH_SPEC>;
#[doc = "Represents the address associated with the outlink descriptor of channel %s"]
pub mod out_eof_des_addr_ch;
#[doc = "Represents the address associated with the outlink descriptor of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_ch::R)."]
pub type OUT_DSCR_CH = crate::Reg<out_dscr_ch::OUT_DSCR_CH_SPEC>;
#[doc = "Represents the address associated with the outlink descriptor of channel %s"]
pub mod out_dscr_ch;
#[doc = "Represents the address associated with the outlink descriptor of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_bf0_ch::R)."]
pub type OUT_DSCR_BF0_CH = crate::Reg<out_dscr_bf0_ch::OUT_DSCR_BF0_CH_SPEC>;
#[doc = "Represents the address associated with the outlink descriptor of channel %s"]
pub mod out_dscr_bf0_ch;
#[doc = "Represents the address associated with the outlink descriptor of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_bf1_ch::R)."]
pub type OUT_DSCR_BF1_CH = crate::Reg<out_dscr_bf1_ch::OUT_DSCR_BF1_CH_SPEC>;
#[doc = "Represents the address associated with the outlink descriptor of channel %s"]
pub mod out_dscr_bf1_ch;
#[doc = "Configures the tx peripheral of channel %s\n\nRead-write, reset value `0x07`. Fields: [`R`](out_peri_sel_ch::R), [`W`](out_peri_sel_ch::W)."]
pub type OUT_PERI_SEL_CH = crate::Reg<out_peri_sel_ch::OUT_PERI_SEL_CH_SPEC>;
#[doc = "Configures the tx peripheral of channel %s"]
pub mod out_peri_sel_ch;
#[doc = "Configures the tx arbiter of channel %s\n\nRead-write, reset value `0`. Fields: [`R`](out_arb_ch::R), [`W`](out_arb_ch::W)."]
pub type OUT_ARB_CH = crate::Reg<out_arb_ch::OUT_ARB_CH_SPEC>;
#[doc = "Configures the tx arbiter of channel %s"]
pub mod out_arb_ch;
#[doc = "Represents the status of the tx reorder module of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](out_ro_status_ch::R)."]
pub type OUT_RO_STATUS_CH = crate::Reg<out_ro_status_ch::OUT_RO_STATUS_CH_SPEC>;
#[doc = "Represents the status of the tx reorder module of channel %s"]
pub mod out_ro_status_ch;
#[doc = "Configures the tx reorder memory of channel 0\n\nRead-write, reset value `0x10`. Fields: [`R`](out_ro_pd_conf_ch0::R), [`W`](out_ro_pd_conf_ch0::W)."]
pub type OUT_RO_PD_CONF_CH0 = crate::Reg<out_ro_pd_conf_ch0::OUT_RO_PD_CONF_CH0_SPEC>;
#[doc = "Configures the tx reorder memory of channel 0"]
pub mod out_ro_pd_conf_ch0;
#[doc = "Configures the tx color convert of channel %s\n\nRead-write, reset value `0x38`. Fields: [`R`](out_color_convert_ch::R), [`W`](out_color_convert_ch::W)."]
pub type OUT_COLOR_CONVERT_CH = crate::Reg<out_color_convert_ch::OUT_COLOR_CONVERT_CH_SPEC>;
#[doc = "Configures the tx color convert of channel %s"]
pub mod out_color_convert_ch;
#[doc = "Configures the tx scramble of channel %s\n\nRead-write, reset value `0`. Fields: [`R`](out_scramble_ch::R), [`W`](out_scramble_ch::W)."]
pub type OUT_SCRAMBLE_CH = crate::Reg<out_scramble_ch::OUT_SCRAMBLE_CH_SPEC>;
#[doc = "Configures the tx scramble of channel %s"]
pub mod out_scramble_ch;
#[doc = "Configures the tx color convert parameter of channel %s\n\nRead-write, reset value `0x012a`. Fields: [`R`](out_color_param0_ch::R), [`W`](out_color_param0_ch::W)."]
pub type OUT_COLOR_PARAM0_CH = crate::Reg<out_color_param0_ch::OUT_COLOR_PARAM0_CH_SPEC>;
#[doc = "Configures the tx color convert parameter of channel %s"]
pub mod out_color_param0_ch;
#[doc = "Configures the tx color convert parameter of channel %s\n\nRead-write, reset value `0x0c86_d999`. Fields: [`R`](out_color_param1_ch::R), [`W`](out_color_param1_ch::W)."]
pub type OUT_COLOR_PARAM1_CH = crate::Reg<out_color_param1_ch::OUT_COLOR_PARAM1_CH_SPEC>;
#[doc = "Configures the tx color convert parameter of channel %s"]
pub mod out_color_param1_ch;
#[doc = "Configures the tx color convert parameter of channel %s\n\nRead-write, reset value `0x001e_712a`. Fields: [`R`](out_color_param2_ch::R), [`W`](out_color_param2_ch::W)."]
pub type OUT_COLOR_PARAM2_CH = crate::Reg<out_color_param2_ch::OUT_COLOR_PARAM2_CH_SPEC>;
#[doc = "Configures the tx color convert parameter of channel %s"]
pub mod out_color_param2_ch;
#[doc = "Configures the tx color convert parameter of channel %s\n\nRead-write, reset value `0x021e_4f30`. Fields: [`R`](out_color_param3_ch::R), [`W`](out_color_param3_ch::W)."]
pub type OUT_COLOR_PARAM3_CH = crate::Reg<out_color_param3_ch::OUT_COLOR_PARAM3_CH_SPEC>;
#[doc = "Configures the tx color convert parameter of channel %s"]
pub mod out_color_param3_ch;
#[doc = "Configures the tx color convert parameter of channel %s\n\nRead-write, reset value `0x0008_112a`. Fields: [`R`](out_color_param4_ch::R), [`W`](out_color_param4_ch::W)."]
pub type OUT_COLOR_PARAM4_CH = crate::Reg<out_color_param4_ch::OUT_COLOR_PARAM4_CH_SPEC>;
#[doc = "Configures the tx color convert parameter of channel %s"]
pub mod out_color_param4_ch;
#[doc = "Configures the tx color convert parameter of channel %s\n\nRead-write, reset value `0x0bad_3000`. Fields: [`R`](out_color_param5_ch::R), [`W`](out_color_param5_ch::W)."]
pub type OUT_COLOR_PARAM5_CH = crate::Reg<out_color_param5_ch::OUT_COLOR_PARAM5_CH_SPEC>;
#[doc = "Configures the tx color convert parameter of channel %s"]
pub mod out_color_param5_ch;
#[doc = "Configures the tx etm of channel %s\n\nRead-write, reset value `0x04`. Fields: [`R`](out_etm_conf_ch::R), [`W`](out_etm_conf_ch::W)."]
pub type OUT_ETM_CONF_CH = crate::Reg<out_etm_conf_ch::OUT_ETM_CONF_CH_SPEC>;
#[doc = "Configures the tx etm of channel %s"]
pub mod out_etm_conf_ch;
#[doc = "Configures the tx block size in dscr port mode\n\nRead-write, reset value `0x0004_8012`. Fields: [`R`](out_dscr_port_blk_ch::R), [`W`](out_dscr_port_blk_ch::W)."]
pub type OUT_DSCR_PORT_BLK_CH = crate::Reg<out_dscr_port_blk_ch::OUT_DSCR_PORT_BLK_CH_SPEC>;
#[doc = "Configures the tx block size in dscr port mode"]
pub mod out_dscr_port_blk_ch;
#[doc = "Configures the rx direction of channel %s\n\nRead-write, reset value `0`. Fields: [`R`](in_conf0_ch::R), [`W`](in_conf0_ch::W)."]
pub type IN_CONF0_CH = crate::Reg<in_conf0_ch::IN_CONF0_CH_SPEC>;
#[doc = "Configures the rx direction of channel %s"]
pub mod in_conf0_ch;
#[doc = "Raw interrupt status of RX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](in_int_raw_ch::R), [`W`](in_int_raw_ch::W)."]
pub type IN_INT_RAW_CH = crate::Reg<in_int_raw_ch::IN_INT_RAW_CH_SPEC>;
#[doc = "Raw interrupt status of RX channel %s"]
pub mod in_int_raw_ch;
#[doc = "Interrupt enable bits of RX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](in_int_ena_ch::R), [`W`](in_int_ena_ch::W)."]
pub type IN_INT_ENA_CH = crate::Reg<in_int_ena_ch::IN_INT_ENA_CH_SPEC>;
#[doc = "Interrupt enable bits of RX channel %s"]
pub mod in_int_ena_ch;
#[doc = "Masked interrupt status of RX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](in_int_st_ch::R)."]
pub type IN_INT_ST_CH = crate::Reg<in_int_st_ch::IN_INT_ST_CH_SPEC>;
#[doc = "Masked interrupt status of RX channel %s"]
pub mod in_int_st_ch;
#[doc = "Interrupt clear bits of RX channel %s\n\nWrite-only, reset value `0`. Fields: [`W`](in_int_clr_ch::W)."]
pub type IN_INT_CLR_CH = crate::Reg<in_int_clr_ch::IN_INT_CLR_CH_SPEC>;
#[doc = "Interrupt clear bits of RX channel %s"]
pub mod in_int_clr_ch;
#[doc = "Represents the status of the rx fifo of channel %s\n\nRead-only, reset value `0x0081_0002`. Fields: [`R`](infifo_status_ch::R)."]
pub type INFIFO_STATUS_CH = crate::Reg<infifo_status_ch::INFIFO_STATUS_CH_SPEC>;
#[doc = "Represents the status of the rx fifo of channel %s"]
pub mod infifo_status_ch;
#[doc = "Configures the rx fifo of channel %s\n\nRead-write, reset value `0x0400`. Fields: [`R`](in_pop_ch::R), [`W`](in_pop_ch::W)."]
pub type IN_POP_CH = crate::Reg<in_pop_ch::IN_POP_CH_SPEC>;
#[doc = "Configures the rx fifo of channel %s"]
pub mod in_pop_ch;
#[doc = "Configures the rx descriptor operations of channel %s\n\nRead-write, reset value `0x0110_0000`. Fields: [`R`](in_link_conf_ch::R), [`W`](in_link_conf_ch::W)."]
pub type IN_LINK_CONF_CH = crate::Reg<in_link_conf_ch::IN_LINK_CONF_CH_SPEC>;
#[doc = "Configures the rx descriptor operations of channel %s"]
pub mod in_link_conf_ch;
#[doc = "Configures the rx descriptor address of channel %s\n\nRead-write, reset value `0`. Fields: [`R`](in_link_addr_ch::R), [`W`](in_link_addr_ch::W)."]
pub type IN_LINK_ADDR_CH = crate::Reg<in_link_addr_ch::IN_LINK_ADDR_CH_SPEC>;
#[doc = "Configures the rx descriptor address of channel %s"]
pub mod in_link_addr_ch;
#[doc = "Represents the working status of the rx descriptor of channel %s\n\nRead-only, reset value `0x0080_0000`. Fields: [`R`](in_state_ch::R)."]
pub type IN_STATE_CH = crate::Reg<in_state_ch::IN_STATE_CH_SPEC>;
#[doc = "Represents the working status of the rx descriptor of channel %s"]
pub mod in_state_ch;
#[doc = "Represents the address associated with the inlink descriptor of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](in_suc_eof_des_addr_ch::R)."]
pub type IN_SUC_EOF_DES_ADDR_CH = crate::Reg<in_suc_eof_des_addr_ch::IN_SUC_EOF_DES_ADDR_CH_SPEC>;
#[doc = "Represents the address associated with the inlink descriptor of channel %s"]
pub mod in_suc_eof_des_addr_ch;
#[doc = "Represents the address associated with the inlink descriptor of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](in_err_eof_des_addr_ch::R)."]
pub type IN_ERR_EOF_DES_ADDR_CH = crate::Reg<in_err_eof_des_addr_ch::IN_ERR_EOF_DES_ADDR_CH_SPEC>;
#[doc = "Represents the address associated with the inlink descriptor of channel %s"]
pub mod in_err_eof_des_addr_ch;
#[doc = "Represents the address associated with the inlink descriptor of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr_ch::R)."]
pub type IN_DSCR_CH = crate::Reg<in_dscr_ch::IN_DSCR_CH_SPEC>;
#[doc = "Represents the address associated with the inlink descriptor of channel %s"]
pub mod in_dscr_ch;
#[doc = "Represents the address associated with the inlink descriptor of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr_bf0_ch::R)."]
pub type IN_DSCR_BF0_CH = crate::Reg<in_dscr_bf0_ch::IN_DSCR_BF0_CH_SPEC>;
#[doc = "Represents the address associated with the inlink descriptor of channel %s"]
pub mod in_dscr_bf0_ch;
#[doc = "Represents the address associated with the inlink descriptor of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr_bf1_ch::R)."]
pub type IN_DSCR_BF1_CH = crate::Reg<in_dscr_bf1_ch::IN_DSCR_BF1_CH_SPEC>;
#[doc = "Represents the address associated with the inlink descriptor of channel %s"]
pub mod in_dscr_bf1_ch;
#[doc = "Configures the rx peripheral of channel %s\n\nRead-write, reset value `0x07`. Fields: [`R`](in_peri_sel_ch::R), [`W`](in_peri_sel_ch::W)."]
pub type IN_PERI_SEL_CH = crate::Reg<in_peri_sel_ch::IN_PERI_SEL_CH_SPEC>;
#[doc = "Configures the rx peripheral of channel %s"]
pub mod in_peri_sel_ch;
#[doc = "Configures the rx arbiter of channel %s\n\nRead-write, reset value `0`. Fields: [`R`](in_arb_ch::R), [`W`](in_arb_ch::W)."]
pub type IN_ARB_CH = crate::Reg<in_arb_ch::IN_ARB_CH_SPEC>;
#[doc = "Configures the rx arbiter of channel %s"]
pub mod in_arb_ch;
#[doc = "Represents the status of the rx reorder module of channel %s\n\nRead-only, reset value `0`. Fields: [`R`](in_ro_status_ch::R)."]
pub type IN_RO_STATUS_CH = crate::Reg<in_ro_status_ch::IN_RO_STATUS_CH_SPEC>;
#[doc = "Represents the status of the rx reorder module of channel %s"]
pub mod in_ro_status_ch;
#[doc = "Configures the rx reorder memory of channel 0\n\nRead-write, reset value `0x10`. Fields: [`R`](in_ro_pd_conf_ch0::R), [`W`](in_ro_pd_conf_ch0::W)."]
pub type IN_RO_PD_CONF_CH0 = crate::Reg<in_ro_pd_conf_ch0::IN_RO_PD_CONF_CH0_SPEC>;
#[doc = "Configures the rx reorder memory of channel 0"]
pub mod in_ro_pd_conf_ch0;
#[doc = "Configures the Rx color convert of channel 0\n\nRead-write, reset value `0x38`. Fields: [`R`](in_color_convert_ch0::R), [`W`](in_color_convert_ch0::W)."]
pub type IN_COLOR_CONVERT_CH0 = crate::Reg<in_color_convert_ch0::IN_COLOR_CONVERT_CH0_SPEC>;
#[doc = "Configures the Rx color convert of channel 0"]
pub mod in_color_convert_ch0;
#[doc = "Configures the rx scramble of channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_scramble_ch0::R), [`W`](in_scramble_ch0::W)."]
pub type IN_SCRAMBLE_CH0 = crate::Reg<in_scramble_ch0::IN_SCRAMBLE_CH0_SPEC>;
#[doc = "Configures the rx scramble of channel 0"]
pub mod in_scramble_ch0;
#[doc = "Configures the rx color convert parameter of channel 0\n\nRead-write, reset value `0x012a`. Fields: [`R`](in_color_param0_ch0::R), [`W`](in_color_param0_ch0::W)."]
pub type IN_COLOR_PARAM0_CH0 = crate::Reg<in_color_param0_ch0::IN_COLOR_PARAM0_CH0_SPEC>;
#[doc = "Configures the rx color convert parameter of channel 0"]
pub mod in_color_param0_ch0;
#[doc = "Configures the rx color convert parameter of channel 0\n\nRead-write, reset value `0x0c86_d999`. Fields: [`R`](in_color_param1_ch0::R), [`W`](in_color_param1_ch0::W)."]
pub type IN_COLOR_PARAM1_CH0 = crate::Reg<in_color_param1_ch0::IN_COLOR_PARAM1_CH0_SPEC>;
#[doc = "Configures the rx color convert parameter of channel 0"]
pub mod in_color_param1_ch0;
#[doc = "Configures the rx color convert parameter of channel 0\n\nRead-write, reset value `0x001e_712a`. Fields: [`R`](in_color_param2_ch0::R), [`W`](in_color_param2_ch0::W)."]
pub type IN_COLOR_PARAM2_CH0 = crate::Reg<in_color_param2_ch0::IN_COLOR_PARAM2_CH0_SPEC>;
#[doc = "Configures the rx color convert parameter of channel 0"]
pub mod in_color_param2_ch0;
#[doc = "Configures the rx color convert parameter of channel 0\n\nRead-write, reset value `0x021e_4f30`. Fields: [`R`](in_color_param3_ch0::R), [`W`](in_color_param3_ch0::W)."]
pub type IN_COLOR_PARAM3_CH0 = crate::Reg<in_color_param3_ch0::IN_COLOR_PARAM3_CH0_SPEC>;
#[doc = "Configures the rx color convert parameter of channel 0"]
pub mod in_color_param3_ch0;
#[doc = "Configures the rx color convert parameter of channel 0\n\nRead-write, reset value `0x0008_112a`. Fields: [`R`](in_color_param4_ch0::R), [`W`](in_color_param4_ch0::W)."]
pub type IN_COLOR_PARAM4_CH0 = crate::Reg<in_color_param4_ch0::IN_COLOR_PARAM4_CH0_SPEC>;
#[doc = "Configures the rx color convert parameter of channel 0"]
pub mod in_color_param4_ch0;
#[doc = "Configures the rx color convert parameter of channel 0\n\nRead-write, reset value `0x0bad_3000`. Fields: [`R`](in_color_param5_ch0::R), [`W`](in_color_param5_ch0::W)."]
pub type IN_COLOR_PARAM5_CH0 = crate::Reg<in_color_param5_ch0::IN_COLOR_PARAM5_CH0_SPEC>;
#[doc = "Configures the rx color convert parameter of channel 0"]
pub mod in_color_param5_ch0;
#[doc = "Configures the rx etm of channel %s\n\nRead-write, reset value `0x04`. Fields: [`R`](in_etm_conf_ch::R), [`W`](in_etm_conf_ch::W)."]
pub type IN_ETM_CONF_CH = crate::Reg<in_etm_conf_ch::IN_ETM_CONF_CH_SPEC>;
#[doc = "Configures the rx etm of channel %s"]
pub mod in_etm_conf_ch;
#[doc = "Represents the status of th axi bus\n\nRead-only, reset value `0`. Fields: [`R`](axi_err::R)."]
pub type AXI_ERR = crate::Reg<axi_err::AXI_ERR_SPEC>;
#[doc = "Represents the status of th axi bus"]
pub mod axi_err;
#[doc = "Configures the reset of axi\n\nRead-write, reset value `0`. Fields: [`R`](rst_conf::R), [`W`](rst_conf::W)."]
pub type RST_CONF = crate::Reg<rst_conf::RST_CONF_SPEC>;
#[doc = "Configures the reset of axi"]
pub mod rst_conf;
#[doc = "The start address of accessible address space.\n\nRead-write, reset value `0`. Fields: [`R`](intr_mem_start_addr::R), [`W`](intr_mem_start_addr::W)."]
pub type INTR_MEM_START_ADDR = crate::Reg<intr_mem_start_addr::INTR_MEM_START_ADDR_SPEC>;
#[doc = "The start address of accessible address space."]
pub mod intr_mem_start_addr;
#[doc = "The end address of accessible address space.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](intr_mem_end_addr::R), [`W`](intr_mem_end_addr::W)."]
pub type INTR_MEM_END_ADDR = crate::Reg<intr_mem_end_addr::INTR_MEM_END_ADDR_SPEC>;
#[doc = "The end address of accessible address space."]
pub mod intr_mem_end_addr;
#[doc = "The start address of accessible address space.\n\nRead-write, reset value `0`. Fields: [`R`](extr_mem_start_addr::R), [`W`](extr_mem_start_addr::W)."]
pub type EXTR_MEM_START_ADDR = crate::Reg<extr_mem_start_addr::EXTR_MEM_START_ADDR_SPEC>;
#[doc = "The start address of accessible address space."]
pub mod extr_mem_start_addr;
#[doc = "The end address of accessible address space.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](extr_mem_end_addr::R), [`W`](extr_mem_end_addr::W)."]
pub type EXTR_MEM_END_ADDR = crate::Reg<extr_mem_end_addr::EXTR_MEM_END_ADDR_SPEC>;
#[doc = "The end address of accessible address space."]
pub mod extr_mem_end_addr;
#[doc = "Configures the tx arbiter\n\nRead-write, reset value `0`. Fields: [`R`](out_arb_config::R), [`W`](out_arb_config::W)."]
pub type OUT_ARB_CONFIG = crate::Reg<out_arb_config::OUT_ARB_CONFIG_SPEC>;
#[doc = "Configures the tx arbiter"]
pub mod out_arb_config;
#[doc = "Configures the rx arbiter\n\nRead-write, reset value `0`. Fields: [`R`](in_arb_config::R), [`W`](in_arb_config::W)."]
pub type IN_ARB_CONFIG = crate::Reg<in_arb_config::IN_ARB_CONFIG_SPEC>;
#[doc = "Configures the rx arbiter"]
pub mod in_arb_config;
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
#[doc = "register version.\n\nRead-write, reset value `0x0230_6190`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "register version."]
pub mod date;
