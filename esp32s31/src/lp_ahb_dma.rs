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
    #[doc = "0x00..0x08 - Raw interrupt status of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_int_raw_ch(self, n: usize) -> AHB_DMA_IN_INT_RAW_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_INT_RAW_CH>::from_ptr(self.ptr.wrapping_add(0 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x08 - Raw interrupt status of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_int_raw_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_INT_RAW_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 16, 2) }
    }
    #[doc = "0x04..0x0c - Masked interrupt status of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_int_st_ch(self, n: usize) -> AHB_DMA_IN_INT_ST_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_INT_ST_CH>::from_ptr(self.ptr.wrapping_add(4 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x0c - Masked interrupt status of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_int_st_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_INT_ST_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 16, 2) }
    }
    #[doc = "0x08..0x10 - Interrupt enable bits of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_int_ena_ch(self, n: usize) -> AHB_DMA_IN_INT_ENA_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_INT_ENA_CH>::from_ptr(self.ptr.wrapping_add(8 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x10 - Interrupt enable bits of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_int_ena_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_INT_ENA_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8), 16, 2) }
    }
    #[doc = "0x0c..0x14 - Interrupt clear bits of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_int_clr_ch(self, n: usize) -> AHB_DMA_IN_INT_CLR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_INT_CLR_CH>::from_ptr(self.ptr.wrapping_add(12 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x14 - Interrupt clear bits of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_int_clr_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_INT_CLR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(12), 16, 2) }
    }
    #[doc = "0x50..0x58 - Raw interrupt status of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_int_raw_ch(self, n: usize) -> AHB_DMA_OUT_INT_RAW_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_INT_RAW_CH>::from_ptr(self.ptr.wrapping_add(80 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x50..0x58 - Raw interrupt status of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_int_raw_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_INT_RAW_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(80), 16, 2) }
    }
    #[doc = "0x54..0x5c - Masked interrupt status of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_int_st_ch(self, n: usize) -> AHB_DMA_OUT_INT_ST_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_INT_ST_CH>::from_ptr(self.ptr.wrapping_add(84 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x54..0x5c - Masked interrupt status of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_int_st_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_INT_ST_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(84), 16, 2) }
    }
    #[doc = "0x58..0x60 - Interrupt enable bits of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_int_ena_ch(self, n: usize) -> AHB_DMA_OUT_INT_ENA_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_INT_ENA_CH>::from_ptr(self.ptr.wrapping_add(88 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x60 - Interrupt enable bits of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_int_ena_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_INT_ENA_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 16, 2) }
    }
    #[doc = "0x5c..0x64 - Interrupt clear bits of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_int_clr_ch(self, n: usize) -> AHB_DMA_OUT_INT_CLR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_INT_CLR_CH>::from_ptr(self.ptr.wrapping_add(92 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5c..0x64 - Interrupt clear bits of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_int_clr_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_INT_CLR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(92), 16, 2) }
    }
    #[doc = "0xa0 - reserved"]
    #[inline(always)]
    pub const fn ahb_dma_ahb_test(self) -> AHB_DMA_AHB_TEST {
        unsafe { <AHB_DMA_AHB_TEST>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Miscellaneous register"]
    #[inline(always)]
    pub const fn ahb_dma_misc_conf(self) -> AHB_DMA_MISC_CONF {
        unsafe { <AHB_DMA_MISC_CONF>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Version control register"]
    #[inline(always)]
    pub const fn ahb_dma_date(self) -> AHB_DMA_DATE {
        unsafe { <AHB_DMA_DATE>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0x100..0x108 - Configuration register 0 of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_conf0_ch(self, n: usize) -> AHB_DMA_IN_CONF0_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_CONF0_CH>::from_ptr(self.ptr.wrapping_add(256 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x108 - Configuration register 0 of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_conf0_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_CONF0_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 256, 2) }
    }
    #[doc = "0x104..0x10c - Configuration register 1 of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_conf1_ch(self, n: usize) -> AHB_DMA_IN_CONF1_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_CONF1_CH>::from_ptr(self.ptr.wrapping_add(260 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x104..0x10c - Configuration register 1 of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_conf1_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_CONF1_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(260), 256, 2) }
    }
    #[doc = "0x108..0x110 - Receive FIFO status of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_infifo_status_ch(self, n: usize) -> AHB_DMA_INFIFO_STATUS_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_INFIFO_STATUS_CH>::from_ptr(self.ptr.wrapping_add(264 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x108..0x110 - Receive FIFO status of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_infifo_status_ch_iter(self) -> crate::ArrayIter<AHB_DMA_INFIFO_STATUS_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(264), 256, 2) }
    }
    #[doc = "0x10c..0x114 - Pop control register of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_pop_ch(self, n: usize) -> AHB_DMA_IN_POP_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_POP_CH>::from_ptr(self.ptr.wrapping_add(268 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10c..0x114 - Pop control register of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_pop_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_POP_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(268), 256, 2) }
    }
    #[doc = "0x110..0x118 - Linked list descriptor configuration and control register of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_link_ch(self, n: usize) -> AHB_DMA_IN_LINK_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_LINK_CH>::from_ptr(self.ptr.wrapping_add(272 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x110..0x118 - Linked list descriptor configuration and control register of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_link_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_LINK_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(272), 256, 2) }
    }
    #[doc = "0x114..0x11c - Link list descriptor address configuration of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_link_addr_ch(self, n: usize) -> AHB_DMA_IN_LINK_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_LINK_ADDR_CH>::from_ptr(self.ptr.wrapping_add(276 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x114..0x11c - Link list descriptor address configuration of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_link_addr_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_LINK_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(276), 256, 2) }
    }
    #[doc = "0x118..0x120 - Receive status of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_state_ch(self, n: usize) -> AHB_DMA_IN_STATE_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_STATE_CH>::from_ptr(self.ptr.wrapping_add(280 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x118..0x120 - Receive status of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_state_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_STATE_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(280), 256, 2) }
    }
    #[doc = "0x11c..0x124 - Receive descriptor address when EOF occurs on RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_suc_eof_des_addr_ch(self, n: usize) -> AHB_DMA_IN_SUC_EOF_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_IN_SUC_EOF_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(284 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11c..0x124 - Receive descriptor address when EOF occurs on RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_suc_eof_des_addr_ch_iter(
        self,
    ) -> crate::ArrayIter<AHB_DMA_IN_SUC_EOF_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(284), 256, 2) }
    }
    #[doc = "0x120..0x128 - Receive descriptor address when errors occur of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_err_eof_des_addr_ch(self, n: usize) -> AHB_DMA_IN_ERR_EOF_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_IN_ERR_EOF_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(288 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x120..0x128 - Receive descriptor address when errors occur of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_err_eof_des_addr_ch_iter(
        self,
    ) -> crate::ArrayIter<AHB_DMA_IN_ERR_EOF_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(288), 256, 2) }
    }
    #[doc = "0x124..0x12c - RX_done inlink descriptor address of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_done_des_addr_ch(self, n: usize) -> AHB_DMA_IN_DONE_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_IN_DONE_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(292 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x124..0x12c - RX_done inlink descriptor address of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_done_des_addr_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_DONE_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(292), 256, 2) }
    }
    #[doc = "0x128..0x130 - Current receive descriptor address of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_dscr_ch(self, n: usize) -> AHB_DMA_IN_DSCR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_DSCR_CH>::from_ptr(self.ptr.wrapping_add(296 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x128..0x130 - Current receive descriptor address of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_dscr_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_DSCR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(296), 256, 2) }
    }
    #[doc = "0x12c..0x134 - The last receive descriptor address of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_dscr_bf0_ch(self, n: usize) -> AHB_DMA_IN_DSCR_BF0_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_DSCR_BF0_CH>::from_ptr(self.ptr.wrapping_add(300 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x12c..0x134 - The last receive descriptor address of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_dscr_bf0_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_DSCR_BF0_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(300), 256, 2) }
    }
    #[doc = "0x130..0x138 - The second-to-last receive descriptor address of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_dscr_bf1_ch(self, n: usize) -> AHB_DMA_IN_DSCR_BF1_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_DSCR_BF1_CH>::from_ptr(self.ptr.wrapping_add(304 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x130..0x138 - The second-to-last receive descriptor address of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_dscr_bf1_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_DSCR_BF1_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(304), 256, 2) }
    }
    #[doc = "0x134..0x13c - Priority register of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_pri_ch(self, n: usize) -> AHB_DMA_IN_PRI_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_PRI_CH>::from_ptr(self.ptr.wrapping_add(308 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x134..0x13c - Priority register of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_pri_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_PRI_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(308), 256, 2) }
    }
    #[doc = "0x138..0x140 - Peripheral selection register of RX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_in_peri_sel_ch(self, n: usize) -> AHB_DMA_IN_PERI_SEL_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_IN_PERI_SEL_CH>::from_ptr(self.ptr.wrapping_add(312 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x138..0x140 - Peripheral selection register of RX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_in_peri_sel_ch_iter(self) -> crate::ArrayIter<AHB_DMA_IN_PERI_SEL_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(312), 256, 2) }
    }
    #[doc = "0x13c..0x144 - RX channel %s arbitration weight configuration register"]
    #[inline(always)]
    pub const fn ahb_dma_rx_ch_arb_weigh_ch(self, n: usize) -> AHB_DMA_RX_CH_ARB_WEIGH_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_RX_CH_ARB_WEIGH_CH>::from_ptr(self.ptr.wrapping_add(316 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x13c..0x144 - RX channel %s arbitration weight configuration register"]
    #[inline(always)]
    pub fn ahb_dma_rx_ch_arb_weigh_ch_iter(self) -> crate::ArrayIter<AHB_DMA_RX_CH_ARB_WEIGH_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(316), 256, 2) }
    }
    #[doc = "0x140..0x148 - RX channel %s weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn ahb_dma_rx_arb_weigh_opt_dir_ch(
        self,
        n: usize,
    ) -> AHB_DMA_RX_ARB_WEIGH_OPT_DIR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_RX_ARB_WEIGH_OPT_DIR_CH>::from_ptr(self.ptr.wrapping_add(320 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x140..0x148 - RX channel %s weight arbitration optimization enable register"]
    #[inline(always)]
    pub fn ahb_dma_rx_arb_weigh_opt_dir_ch_iter(
        self,
    ) -> crate::ArrayIter<AHB_DMA_RX_ARB_WEIGH_OPT_DIR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(320), 256, 2) }
    }
    #[doc = "0x180 - Configuration register 0 of TX channel 0"]
    #[inline(always)]
    pub const fn ahb_dma_out_conf0_ch0(self) -> AHB_DMA_OUT_CONF0_CH0 {
        unsafe { <AHB_DMA_OUT_CONF0_CH0>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184..0x18c - Configuration register 1 of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_conf1_ch(self, n: usize) -> AHB_DMA_OUT_CONF1_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_CONF1_CH>::from_ptr(self.ptr.wrapping_add(388 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x184..0x18c - Configuration register 1 of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_conf1_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_CONF1_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(388), 256, 2) }
    }
    #[doc = "0x188..0x190 - Transmit FIFO status of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_outfifo_status_ch(self, n: usize) -> AHB_DMA_OUTFIFO_STATUS_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_OUTFIFO_STATUS_CH>::from_ptr(self.ptr.wrapping_add(392 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x188..0x190 - Transmit FIFO status of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_outfifo_status_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUTFIFO_STATUS_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(392), 256, 2) }
    }
    #[doc = "0x18c..0x194 - Push control register of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_push_ch(self, n: usize) -> AHB_DMA_OUT_PUSH_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_PUSH_CH>::from_ptr(self.ptr.wrapping_add(396 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x18c..0x194 - Push control register of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_push_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_PUSH_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(396), 256, 2) }
    }
    #[doc = "0x190..0x198 - Linked list descriptor configuration and control register of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_link_ch(self, n: usize) -> AHB_DMA_OUT_LINK_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_LINK_CH>::from_ptr(self.ptr.wrapping_add(400 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x190..0x198 - Linked list descriptor configuration and control register of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_link_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_LINK_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(400), 256, 2) }
    }
    #[doc = "0x194..0x19c - Link list descriptor address configuration of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_link_addr_ch(self, n: usize) -> AHB_DMA_OUT_LINK_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_LINK_ADDR_CH>::from_ptr(self.ptr.wrapping_add(404 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x194..0x19c - Link list descriptor address configuration of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_link_addr_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_LINK_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(404), 256, 2) }
    }
    #[doc = "0x198..0x1a0 - Transmit status of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_state_ch(self, n: usize) -> AHB_DMA_OUT_STATE_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_STATE_CH>::from_ptr(self.ptr.wrapping_add(408 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x198..0x1a0 - Transmit status of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_state_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_STATE_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(408), 256, 2) }
    }
    #[doc = "0x19c..0x1a4 - Transmit descriptor address when EOF occurs on TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_eof_des_addr_ch(self, n: usize) -> AHB_DMA_OUT_EOF_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_OUT_EOF_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(412 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x19c..0x1a4 - Transmit descriptor address when EOF occurs on TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_eof_des_addr_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_EOF_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(412), 256, 2) }
    }
    #[doc = "0x1a0..0x1a8 - The last transmit descriptor address when EOF occurs on TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_eof_bfr_des_addr_ch(
        self,
        n: usize,
    ) -> AHB_DMA_OUT_EOF_BFR_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_OUT_EOF_BFR_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(416 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1a0..0x1a8 - The last transmit descriptor address when EOF occurs on TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_eof_bfr_des_addr_ch_iter(
        self,
    ) -> crate::ArrayIter<AHB_DMA_OUT_EOF_BFR_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(416), 256, 2) }
    }
    #[doc = "0x1a4..0x1ac - TX done outlink descriptor address of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_done_des_addr_ch(self, n: usize) -> AHB_DMA_OUT_DONE_DES_ADDR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_OUT_DONE_DES_ADDR_CH>::from_ptr(self.ptr.wrapping_add(420 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1a4..0x1ac - TX done outlink descriptor address of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_done_des_addr_ch_iter(
        self,
    ) -> crate::ArrayIter<AHB_DMA_OUT_DONE_DES_ADDR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(420), 256, 2) }
    }
    #[doc = "0x1a8..0x1b0 - Current transmit descriptor address of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_dscr_ch(self, n: usize) -> AHB_DMA_OUT_DSCR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_DSCR_CH>::from_ptr(self.ptr.wrapping_add(424 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1a8..0x1b0 - Current transmit descriptor address of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_dscr_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_DSCR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(424), 256, 2) }
    }
    #[doc = "0x1ac..0x1b4 - The last transmit descriptor address of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_dscr_bf0_ch(self, n: usize) -> AHB_DMA_OUT_DSCR_BF0_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_DSCR_BF0_CH>::from_ptr(self.ptr.wrapping_add(428 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1ac..0x1b4 - The last transmit descriptor address of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_dscr_bf0_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_DSCR_BF0_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(428), 256, 2) }
    }
    #[doc = "0x1b0..0x1b8 - The second-to-last transmit descriptor address of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_dscr_bf1_ch(self, n: usize) -> AHB_DMA_OUT_DSCR_BF1_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_DSCR_BF1_CH>::from_ptr(self.ptr.wrapping_add(432 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1b0..0x1b8 - The second-to-last transmit descriptor address of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_dscr_bf1_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_DSCR_BF1_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(432), 256, 2) }
    }
    #[doc = "0x1b4..0x1bc - Priority register of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_pri_ch(self, n: usize) -> AHB_DMA_OUT_PRI_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_PRI_CH>::from_ptr(self.ptr.wrapping_add(436 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1b4..0x1bc - Priority register of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_pri_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_PRI_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(436), 256, 2) }
    }
    #[doc = "0x1b8..0x1c0 - Peripheral selection register of TX channel %s"]
    #[inline(always)]
    pub const fn ahb_dma_out_peri_sel_ch(self, n: usize) -> AHB_DMA_OUT_PERI_SEL_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <AHB_DMA_OUT_PERI_SEL_CH>::from_ptr(self.ptr.wrapping_add(440 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1b8..0x1c0 - Peripheral selection register of TX channel %s"]
    #[inline(always)]
    pub fn ahb_dma_out_peri_sel_ch_iter(self) -> crate::ArrayIter<AHB_DMA_OUT_PERI_SEL_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(440), 256, 2) }
    }
    #[doc = "0x1bc..0x1c4 - TX channel %s arbitration weight configuration register"]
    #[inline(always)]
    pub const fn ahb_dma_tx_ch_arb_weigh_ch(self, n: usize) -> AHB_DMA_TX_CH_ARB_WEIGH_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_TX_CH_ARB_WEIGH_CH>::from_ptr(self.ptr.wrapping_add(444 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1bc..0x1c4 - TX channel %s arbitration weight configuration register"]
    #[inline(always)]
    pub fn ahb_dma_tx_ch_arb_weigh_ch_iter(self) -> crate::ArrayIter<AHB_DMA_TX_CH_ARB_WEIGH_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(444), 256, 2) }
    }
    #[doc = "0x1c0..0x1c8 - TX channel %s weight arbitration optimization enable register"]
    #[inline(always)]
    pub const fn ahb_dma_tx_arb_weigh_opt_dir_ch(
        self,
        n: usize,
    ) -> AHB_DMA_TX_ARB_WEIGH_OPT_DIR_CH {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe {
            <AHB_DMA_TX_ARB_WEIGH_OPT_DIR_CH>::from_ptr(self.ptr.wrapping_add(448 + n * 256).cast())
        }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1c0..0x1c8 - TX channel %s weight arbitration optimization enable register"]
    #[inline(always)]
    pub fn ahb_dma_tx_arb_weigh_opt_dir_ch_iter(
        self,
    ) -> crate::ArrayIter<AHB_DMA_TX_ARB_WEIGH_OPT_DIR_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(448), 256, 2) }
    }
    #[doc = "0x280 - Configuration register 0 of TX channel 1"]
    #[inline(always)]
    pub const fn ahb_dma_out_conf0_ch1(self) -> AHB_DMA_OUT_CONF0_CH1 {
        unsafe { <AHB_DMA_OUT_CONF0_CH1>::from_ptr(self.ptr.wrapping_add(640).cast()) }
    }
    #[doc = "0x600 - Accessible address space start address configuration register"]
    #[inline(always)]
    pub const fn ahb_dma_intr_mem_start_addr(self) -> AHB_DMA_INTR_MEM_START_ADDR {
        unsafe { <AHB_DMA_INTR_MEM_START_ADDR>::from_ptr(self.ptr.wrapping_add(1536).cast()) }
    }
    #[doc = "0x604 - Accessible address space end address configuration register"]
    #[inline(always)]
    pub const fn ahb_dma_intr_mem_end_addr(self) -> AHB_DMA_INTR_MEM_END_ADDR {
        unsafe { <AHB_DMA_INTR_MEM_END_ADDR>::from_ptr(self.ptr.wrapping_add(1540).cast()) }
    }
    #[doc = "0x608 - TX arbitration timeout configuration register"]
    #[inline(always)]
    pub const fn ahb_dma_arb_timeout(self) -> AHB_DMA_ARB_TIMEOUT {
        unsafe { <AHB_DMA_ARB_TIMEOUT>::from_ptr(self.ptr.wrapping_add(1544).cast()) }
    }
    #[doc = "0x610 - TX weight arbitration enable register"]
    #[inline(always)]
    pub const fn ahb_dma_weight_en(self) -> AHB_DMA_WEIGHT_EN {
        unsafe { <AHB_DMA_WEIGHT_EN>::from_ptr(self.ptr.wrapping_add(1552).cast()) }
    }
    #[doc = "0x618 - Module clock force on register"]
    #[inline(always)]
    pub const fn ahb_dma_module_clk_en(self) -> AHB_DMA_MODULE_CLK_EN {
        unsafe { <AHB_DMA_MODULE_CLK_EN>::from_ptr(self.ptr.wrapping_add(1560).cast()) }
    }
    #[doc = "0x620 - AHB response error status 0 register"]
    #[inline(always)]
    pub const fn ahb_dma_ahbinf_resp_err_status0(self) -> AHB_DMA_AHBINF_RESP_ERR_STATUS0 {
        unsafe { <AHB_DMA_AHBINF_RESP_ERR_STATUS0>::from_ptr(self.ptr.wrapping_add(1568).cast()) }
    }
    #[doc = "0x624 - AHB response error status 1 register"]
    #[inline(always)]
    pub const fn ahb_dma_ahbinf_resp_err_status1(self) -> AHB_DMA_AHBINF_RESP_ERR_STATUS1 {
        unsafe { <AHB_DMA_AHBINF_RESP_ERR_STATUS1>::from_ptr(self.ptr.wrapping_add(1572).cast()) }
    }
}
#[doc = "Raw interrupt status of RX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_in_int_raw_ch::R), [`W`](ahb_dma_in_int_raw_ch::W)."]
pub type AHB_DMA_IN_INT_RAW_CH = crate::Reg<ahb_dma_in_int_raw_ch::AHB_DMA_IN_INT_RAW_CH_SPEC>;
#[doc = "Raw interrupt status of RX channel %s"]
pub mod ahb_dma_in_int_raw_ch;
#[doc = "Masked interrupt status of RX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_in_int_st_ch::R)."]
pub type AHB_DMA_IN_INT_ST_CH = crate::Reg<ahb_dma_in_int_st_ch::AHB_DMA_IN_INT_ST_CH_SPEC>;
#[doc = "Masked interrupt status of RX channel %s"]
pub mod ahb_dma_in_int_st_ch;
#[doc = "Interrupt enable bits of RX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_in_int_ena_ch::R), [`W`](ahb_dma_in_int_ena_ch::W)."]
pub type AHB_DMA_IN_INT_ENA_CH = crate::Reg<ahb_dma_in_int_ena_ch::AHB_DMA_IN_INT_ENA_CH_SPEC>;
#[doc = "Interrupt enable bits of RX channel %s"]
pub mod ahb_dma_in_int_ena_ch;
#[doc = "Interrupt clear bits of RX channel %s\n\nWrite-only, reset value `0`. Fields: [`W`](ahb_dma_in_int_clr_ch::W)."]
pub type AHB_DMA_IN_INT_CLR_CH = crate::Reg<ahb_dma_in_int_clr_ch::AHB_DMA_IN_INT_CLR_CH_SPEC>;
#[doc = "Interrupt clear bits of RX channel %s"]
pub mod ahb_dma_in_int_clr_ch;
#[doc = "Raw interrupt status of TX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_out_int_raw_ch::R), [`W`](ahb_dma_out_int_raw_ch::W)."]
pub type AHB_DMA_OUT_INT_RAW_CH = crate::Reg<ahb_dma_out_int_raw_ch::AHB_DMA_OUT_INT_RAW_CH_SPEC>;
#[doc = "Raw interrupt status of TX channel %s"]
pub mod ahb_dma_out_int_raw_ch;
#[doc = "Masked interrupt status of TX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_out_int_st_ch::R)."]
pub type AHB_DMA_OUT_INT_ST_CH = crate::Reg<ahb_dma_out_int_st_ch::AHB_DMA_OUT_INT_ST_CH_SPEC>;
#[doc = "Masked interrupt status of TX channel %s"]
pub mod ahb_dma_out_int_st_ch;
#[doc = "Interrupt enable bits of TX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_out_int_ena_ch::R), [`W`](ahb_dma_out_int_ena_ch::W)."]
pub type AHB_DMA_OUT_INT_ENA_CH = crate::Reg<ahb_dma_out_int_ena_ch::AHB_DMA_OUT_INT_ENA_CH_SPEC>;
#[doc = "Interrupt enable bits of TX channel %s"]
pub mod ahb_dma_out_int_ena_ch;
#[doc = "Interrupt clear bits of TX channel %s\n\nWrite-only, reset value `0`. Fields: [`W`](ahb_dma_out_int_clr_ch::W)."]
pub type AHB_DMA_OUT_INT_CLR_CH = crate::Reg<ahb_dma_out_int_clr_ch::AHB_DMA_OUT_INT_CLR_CH_SPEC>;
#[doc = "Interrupt clear bits of TX channel %s"]
pub mod ahb_dma_out_int_clr_ch;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_ahb_test::R), [`W`](ahb_dma_ahb_test::W)."]
pub type AHB_DMA_AHB_TEST = crate::Reg<ahb_dma_ahb_test::AHB_DMA_AHB_TEST_SPEC>;
#[doc = "reserved"]
pub mod ahb_dma_ahb_test;
#[doc = "Miscellaneous register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_misc_conf::R), [`W`](ahb_dma_misc_conf::W)."]
pub type AHB_DMA_MISC_CONF = crate::Reg<ahb_dma_misc_conf::AHB_DMA_MISC_CONF_SPEC>;
#[doc = "Miscellaneous register"]
pub mod ahb_dma_misc_conf;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_5230`. Fields: [`R`](ahb_dma_date::R), [`W`](ahb_dma_date::W)."]
pub type AHB_DMA_DATE = crate::Reg<ahb_dma_date::AHB_DMA_DATE_SPEC>;
#[doc = "Version control register"]
pub mod ahb_dma_date;
#[doc = "Configuration register 0 of RX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_in_conf0_ch::R), [`W`](ahb_dma_in_conf0_ch::W)."]
pub type AHB_DMA_IN_CONF0_CH = crate::Reg<ahb_dma_in_conf0_ch::AHB_DMA_IN_CONF0_CH_SPEC>;
#[doc = "Configuration register 0 of RX channel %s"]
pub mod ahb_dma_in_conf0_ch;
#[doc = "Configuration register 1 of RX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_in_conf1_ch::R), [`W`](ahb_dma_in_conf1_ch::W)."]
pub type AHB_DMA_IN_CONF1_CH = crate::Reg<ahb_dma_in_conf1_ch::AHB_DMA_IN_CONF1_CH_SPEC>;
#[doc = "Configuration register 1 of RX channel %s"]
pub mod ahb_dma_in_conf1_ch;
#[doc = "Receive FIFO status of RX channel %s\n\nRead-only, reset value `0x0780_0003`. Fields: [`R`](ahb_dma_infifo_status_ch::R)."]
pub type AHB_DMA_INFIFO_STATUS_CH =
    crate::Reg<ahb_dma_infifo_status_ch::AHB_DMA_INFIFO_STATUS_CH_SPEC>;
#[doc = "Receive FIFO status of RX channel %s"]
pub mod ahb_dma_infifo_status_ch;
#[doc = "Pop control register of RX channel %s\n\nRead-write, reset value `0x0800`. Fields: [`R`](ahb_dma_in_pop_ch::R), [`W`](ahb_dma_in_pop_ch::W)."]
pub type AHB_DMA_IN_POP_CH = crate::Reg<ahb_dma_in_pop_ch::AHB_DMA_IN_POP_CH_SPEC>;
#[doc = "Pop control register of RX channel %s"]
pub mod ahb_dma_in_pop_ch;
#[doc = "Linked list descriptor configuration and control register of RX channel %s\n\nRead-write, reset value `0x11`. Fields: [`R`](ahb_dma_in_link_ch::R), [`W`](ahb_dma_in_link_ch::W)."]
pub type AHB_DMA_IN_LINK_CH = crate::Reg<ahb_dma_in_link_ch::AHB_DMA_IN_LINK_CH_SPEC>;
#[doc = "Linked list descriptor configuration and control register of RX channel %s"]
pub mod ahb_dma_in_link_ch;
#[doc = "Link list descriptor address configuration of RX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_in_link_addr_ch::R), [`W`](ahb_dma_in_link_addr_ch::W)."]
pub type AHB_DMA_IN_LINK_ADDR_CH =
    crate::Reg<ahb_dma_in_link_addr_ch::AHB_DMA_IN_LINK_ADDR_CH_SPEC>;
#[doc = "Link list descriptor address configuration of RX channel %s"]
pub mod ahb_dma_in_link_addr_ch;
#[doc = "Receive status of RX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_in_state_ch::R)."]
pub type AHB_DMA_IN_STATE_CH = crate::Reg<ahb_dma_in_state_ch::AHB_DMA_IN_STATE_CH_SPEC>;
#[doc = "Receive status of RX channel %s"]
pub mod ahb_dma_in_state_ch;
#[doc = "Receive descriptor address when EOF occurs on RX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_in_suc_eof_des_addr_ch::R)."]
pub type AHB_DMA_IN_SUC_EOF_DES_ADDR_CH =
    crate::Reg<ahb_dma_in_suc_eof_des_addr_ch::AHB_DMA_IN_SUC_EOF_DES_ADDR_CH_SPEC>;
#[doc = "Receive descriptor address when EOF occurs on RX channel %s"]
pub mod ahb_dma_in_suc_eof_des_addr_ch;
#[doc = "Receive descriptor address when errors occur of RX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_in_err_eof_des_addr_ch::R)."]
pub type AHB_DMA_IN_ERR_EOF_DES_ADDR_CH =
    crate::Reg<ahb_dma_in_err_eof_des_addr_ch::AHB_DMA_IN_ERR_EOF_DES_ADDR_CH_SPEC>;
#[doc = "Receive descriptor address when errors occur of RX channel %s"]
pub mod ahb_dma_in_err_eof_des_addr_ch;
#[doc = "RX_done inlink descriptor address of RX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_in_done_des_addr_ch::R)."]
pub type AHB_DMA_IN_DONE_DES_ADDR_CH =
    crate::Reg<ahb_dma_in_done_des_addr_ch::AHB_DMA_IN_DONE_DES_ADDR_CH_SPEC>;
#[doc = "RX_done inlink descriptor address of RX channel %s"]
pub mod ahb_dma_in_done_des_addr_ch;
#[doc = "Current receive descriptor address of RX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_in_dscr_ch::R)."]
pub type AHB_DMA_IN_DSCR_CH = crate::Reg<ahb_dma_in_dscr_ch::AHB_DMA_IN_DSCR_CH_SPEC>;
#[doc = "Current receive descriptor address of RX channel %s"]
pub mod ahb_dma_in_dscr_ch;
#[doc = "The last receive descriptor address of RX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_in_dscr_bf0_ch::R)."]
pub type AHB_DMA_IN_DSCR_BF0_CH = crate::Reg<ahb_dma_in_dscr_bf0_ch::AHB_DMA_IN_DSCR_BF0_CH_SPEC>;
#[doc = "The last receive descriptor address of RX channel %s"]
pub mod ahb_dma_in_dscr_bf0_ch;
#[doc = "The second-to-last receive descriptor address of RX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_in_dscr_bf1_ch::R)."]
pub type AHB_DMA_IN_DSCR_BF1_CH = crate::Reg<ahb_dma_in_dscr_bf1_ch::AHB_DMA_IN_DSCR_BF1_CH_SPEC>;
#[doc = "The second-to-last receive descriptor address of RX channel %s"]
pub mod ahb_dma_in_dscr_bf1_ch;
#[doc = "Priority register of RX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_in_pri_ch::R), [`W`](ahb_dma_in_pri_ch::W)."]
pub type AHB_DMA_IN_PRI_CH = crate::Reg<ahb_dma_in_pri_ch::AHB_DMA_IN_PRI_CH_SPEC>;
#[doc = "Priority register of RX channel %s"]
pub mod ahb_dma_in_pri_ch;
#[doc = "Peripheral selection register of RX channel %s\n\nRead-write, reset value `0x3f`. Fields: [`R`](ahb_dma_in_peri_sel_ch::R), [`W`](ahb_dma_in_peri_sel_ch::W)."]
pub type AHB_DMA_IN_PERI_SEL_CH = crate::Reg<ahb_dma_in_peri_sel_ch::AHB_DMA_IN_PERI_SEL_CH_SPEC>;
#[doc = "Peripheral selection register of RX channel %s"]
pub mod ahb_dma_in_peri_sel_ch;
#[doc = "RX channel %s arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_rx_ch_arb_weigh_ch::R), [`W`](ahb_dma_rx_ch_arb_weigh_ch::W)."]
pub type AHB_DMA_RX_CH_ARB_WEIGH_CH =
    crate::Reg<ahb_dma_rx_ch_arb_weigh_ch::AHB_DMA_RX_CH_ARB_WEIGH_CH_SPEC>;
#[doc = "RX channel %s arbitration weight configuration register"]
pub mod ahb_dma_rx_ch_arb_weigh_ch;
#[doc = "RX channel %s weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_rx_arb_weigh_opt_dir_ch::R), [`W`](ahb_dma_rx_arb_weigh_opt_dir_ch::W)."]
pub type AHB_DMA_RX_ARB_WEIGH_OPT_DIR_CH =
    crate::Reg<ahb_dma_rx_arb_weigh_opt_dir_ch::AHB_DMA_RX_ARB_WEIGH_OPT_DIR_CH_SPEC>;
#[doc = "RX channel %s weight arbitration optimization enable register"]
pub mod ahb_dma_rx_arb_weigh_opt_dir_ch;
#[doc = "Configuration register 0 of TX channel 0\n\nRead-write, reset value `0x08`. Fields: [`R`](ahb_dma_out_conf0_ch0::R), [`W`](ahb_dma_out_conf0_ch0::W)."]
pub type AHB_DMA_OUT_CONF0_CH0 = crate::Reg<ahb_dma_out_conf0_ch0::AHB_DMA_OUT_CONF0_CH0_SPEC>;
#[doc = "Configuration register 0 of TX channel 0"]
pub mod ahb_dma_out_conf0_ch0;
#[doc = "Configuration register 1 of TX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_out_conf1_ch::R), [`W`](ahb_dma_out_conf1_ch::W)."]
pub type AHB_DMA_OUT_CONF1_CH = crate::Reg<ahb_dma_out_conf1_ch::AHB_DMA_OUT_CONF1_CH_SPEC>;
#[doc = "Configuration register 1 of TX channel %s"]
pub mod ahb_dma_out_conf1_ch;
#[doc = "Transmit FIFO status of TX channel %s\n\nRead-only, reset value `0x0780_0002`. Fields: [`R`](ahb_dma_outfifo_status_ch::R)."]
pub type AHB_DMA_OUTFIFO_STATUS_CH =
    crate::Reg<ahb_dma_outfifo_status_ch::AHB_DMA_OUTFIFO_STATUS_CH_SPEC>;
#[doc = "Transmit FIFO status of TX channel %s"]
pub mod ahb_dma_outfifo_status_ch;
#[doc = "Push control register of TX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_out_push_ch::R), [`W`](ahb_dma_out_push_ch::W)."]
pub type AHB_DMA_OUT_PUSH_CH = crate::Reg<ahb_dma_out_push_ch::AHB_DMA_OUT_PUSH_CH_SPEC>;
#[doc = "Push control register of TX channel %s"]
pub mod ahb_dma_out_push_ch;
#[doc = "Linked list descriptor configuration and control register of TX channel %s\n\nRead-write, reset value `0x08`. Fields: [`R`](ahb_dma_out_link_ch::R), [`W`](ahb_dma_out_link_ch::W)."]
pub type AHB_DMA_OUT_LINK_CH = crate::Reg<ahb_dma_out_link_ch::AHB_DMA_OUT_LINK_CH_SPEC>;
#[doc = "Linked list descriptor configuration and control register of TX channel %s"]
pub mod ahb_dma_out_link_ch;
#[doc = "Link list descriptor address configuration of TX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_out_link_addr_ch::R), [`W`](ahb_dma_out_link_addr_ch::W)."]
pub type AHB_DMA_OUT_LINK_ADDR_CH =
    crate::Reg<ahb_dma_out_link_addr_ch::AHB_DMA_OUT_LINK_ADDR_CH_SPEC>;
#[doc = "Link list descriptor address configuration of TX channel %s"]
pub mod ahb_dma_out_link_addr_ch;
#[doc = "Transmit status of TX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_out_state_ch::R)."]
pub type AHB_DMA_OUT_STATE_CH = crate::Reg<ahb_dma_out_state_ch::AHB_DMA_OUT_STATE_CH_SPEC>;
#[doc = "Transmit status of TX channel %s"]
pub mod ahb_dma_out_state_ch;
#[doc = "Transmit descriptor address when EOF occurs on TX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_out_eof_des_addr_ch::R)."]
pub type AHB_DMA_OUT_EOF_DES_ADDR_CH =
    crate::Reg<ahb_dma_out_eof_des_addr_ch::AHB_DMA_OUT_EOF_DES_ADDR_CH_SPEC>;
#[doc = "Transmit descriptor address when EOF occurs on TX channel %s"]
pub mod ahb_dma_out_eof_des_addr_ch;
#[doc = "The last transmit descriptor address when EOF occurs on TX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_out_eof_bfr_des_addr_ch::R)."]
pub type AHB_DMA_OUT_EOF_BFR_DES_ADDR_CH =
    crate::Reg<ahb_dma_out_eof_bfr_des_addr_ch::AHB_DMA_OUT_EOF_BFR_DES_ADDR_CH_SPEC>;
#[doc = "The last transmit descriptor address when EOF occurs on TX channel %s"]
pub mod ahb_dma_out_eof_bfr_des_addr_ch;
#[doc = "TX done outlink descriptor address of TX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_out_done_des_addr_ch::R)."]
pub type AHB_DMA_OUT_DONE_DES_ADDR_CH =
    crate::Reg<ahb_dma_out_done_des_addr_ch::AHB_DMA_OUT_DONE_DES_ADDR_CH_SPEC>;
#[doc = "TX done outlink descriptor address of TX channel %s"]
pub mod ahb_dma_out_done_des_addr_ch;
#[doc = "Current transmit descriptor address of TX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_out_dscr_ch::R)."]
pub type AHB_DMA_OUT_DSCR_CH = crate::Reg<ahb_dma_out_dscr_ch::AHB_DMA_OUT_DSCR_CH_SPEC>;
#[doc = "Current transmit descriptor address of TX channel %s"]
pub mod ahb_dma_out_dscr_ch;
#[doc = "The last transmit descriptor address of TX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_out_dscr_bf0_ch::R)."]
pub type AHB_DMA_OUT_DSCR_BF0_CH =
    crate::Reg<ahb_dma_out_dscr_bf0_ch::AHB_DMA_OUT_DSCR_BF0_CH_SPEC>;
#[doc = "The last transmit descriptor address of TX channel %s"]
pub mod ahb_dma_out_dscr_bf0_ch;
#[doc = "The second-to-last transmit descriptor address of TX channel %s\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_out_dscr_bf1_ch::R)."]
pub type AHB_DMA_OUT_DSCR_BF1_CH =
    crate::Reg<ahb_dma_out_dscr_bf1_ch::AHB_DMA_OUT_DSCR_BF1_CH_SPEC>;
#[doc = "The second-to-last transmit descriptor address of TX channel %s"]
pub mod ahb_dma_out_dscr_bf1_ch;
#[doc = "Priority register of TX channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_out_pri_ch::R), [`W`](ahb_dma_out_pri_ch::W)."]
pub type AHB_DMA_OUT_PRI_CH = crate::Reg<ahb_dma_out_pri_ch::AHB_DMA_OUT_PRI_CH_SPEC>;
#[doc = "Priority register of TX channel %s"]
pub mod ahb_dma_out_pri_ch;
#[doc = "Peripheral selection register of TX channel %s\n\nRead-write, reset value `0x3f`. Fields: [`R`](ahb_dma_out_peri_sel_ch::R), [`W`](ahb_dma_out_peri_sel_ch::W)."]
pub type AHB_DMA_OUT_PERI_SEL_CH =
    crate::Reg<ahb_dma_out_peri_sel_ch::AHB_DMA_OUT_PERI_SEL_CH_SPEC>;
#[doc = "Peripheral selection register of TX channel %s"]
pub mod ahb_dma_out_peri_sel_ch;
#[doc = "TX channel %s arbitration weight configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_tx_ch_arb_weigh_ch::R), [`W`](ahb_dma_tx_ch_arb_weigh_ch::W)."]
pub type AHB_DMA_TX_CH_ARB_WEIGH_CH =
    crate::Reg<ahb_dma_tx_ch_arb_weigh_ch::AHB_DMA_TX_CH_ARB_WEIGH_CH_SPEC>;
#[doc = "TX channel %s arbitration weight configuration register"]
pub mod ahb_dma_tx_ch_arb_weigh_ch;
#[doc = "TX channel %s weight arbitration optimization enable register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_tx_arb_weigh_opt_dir_ch::R), [`W`](ahb_dma_tx_arb_weigh_opt_dir_ch::W)."]
pub type AHB_DMA_TX_ARB_WEIGH_OPT_DIR_CH =
    crate::Reg<ahb_dma_tx_arb_weigh_opt_dir_ch::AHB_DMA_TX_ARB_WEIGH_OPT_DIR_CH_SPEC>;
#[doc = "TX channel %s weight arbitration optimization enable register"]
pub mod ahb_dma_tx_arb_weigh_opt_dir_ch;
#[doc = "Configuration register 0 of TX channel 1\n\nRead-write, reset value `0x08`. Fields: [`R`](ahb_dma_out_conf0_ch1::R), [`W`](ahb_dma_out_conf0_ch1::W)."]
pub type AHB_DMA_OUT_CONF0_CH1 = crate::Reg<ahb_dma_out_conf0_ch1::AHB_DMA_OUT_CONF0_CH1_SPEC>;
#[doc = "Configuration register 0 of TX channel 1"]
pub mod ahb_dma_out_conf0_ch1;
#[doc = "Accessible address space start address configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_intr_mem_start_addr::R), [`W`](ahb_dma_intr_mem_start_addr::W)."]
pub type AHB_DMA_INTR_MEM_START_ADDR =
    crate::Reg<ahb_dma_intr_mem_start_addr::AHB_DMA_INTR_MEM_START_ADDR_SPEC>;
#[doc = "Accessible address space start address configuration register"]
pub mod ahb_dma_intr_mem_start_addr;
#[doc = "Accessible address space end address configuration register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](ahb_dma_intr_mem_end_addr::R), [`W`](ahb_dma_intr_mem_end_addr::W)."]
pub type AHB_DMA_INTR_MEM_END_ADDR =
    crate::Reg<ahb_dma_intr_mem_end_addr::AHB_DMA_INTR_MEM_END_ADDR_SPEC>;
#[doc = "Accessible address space end address configuration register"]
pub mod ahb_dma_intr_mem_end_addr;
#[doc = "TX arbitration timeout configuration register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_arb_timeout::R), [`W`](ahb_dma_arb_timeout::W)."]
pub type AHB_DMA_ARB_TIMEOUT = crate::Reg<ahb_dma_arb_timeout::AHB_DMA_ARB_TIMEOUT_SPEC>;
#[doc = "TX arbitration timeout configuration register"]
pub mod ahb_dma_arb_timeout;
#[doc = "TX weight arbitration enable register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_dma_weight_en::R), [`W`](ahb_dma_weight_en::W)."]
pub type AHB_DMA_WEIGHT_EN = crate::Reg<ahb_dma_weight_en::AHB_DMA_WEIGHT_EN_SPEC>;
#[doc = "TX weight arbitration enable register"]
pub mod ahb_dma_weight_en;
#[doc = "Module clock force on register\n\nRead-write, reset value `0x1831_8c63`. Fields: [`R`](ahb_dma_module_clk_en::R), [`W`](ahb_dma_module_clk_en::W)."]
pub type AHB_DMA_MODULE_CLK_EN = crate::Reg<ahb_dma_module_clk_en::AHB_DMA_MODULE_CLK_EN_SPEC>;
#[doc = "Module clock force on register"]
pub mod ahb_dma_module_clk_en;
#[doc = "AHB response error status 0 register\n\nRead-only, reset value `0`. Fields: [`R`](ahb_dma_ahbinf_resp_err_status0::R)."]
pub type AHB_DMA_AHBINF_RESP_ERR_STATUS0 =
    crate::Reg<ahb_dma_ahbinf_resp_err_status0::AHB_DMA_AHBINF_RESP_ERR_STATUS0_SPEC>;
#[doc = "AHB response error status 0 register"]
pub mod ahb_dma_ahbinf_resp_err_status0;
#[doc = "AHB response error status 1 register\n\nRead-only, reset value `0x3e`. Fields: [`R`](ahb_dma_ahbinf_resp_err_status1::R)."]
pub type AHB_DMA_AHBINF_RESP_ERR_STATUS1 =
    crate::Reg<ahb_dma_ahbinf_resp_err_status1::AHB_DMA_AHBINF_RESP_ERR_STATUS1_SPEC>;
#[doc = "AHB response error status 1 register"]
pub mod ahb_dma_ahbinf_resp_err_status1;
