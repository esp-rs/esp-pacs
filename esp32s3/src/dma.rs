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
    #[doc = "0x00..0x3c0 - Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_WIGHT_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_WIGHT_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?"]
    #[inline(always)]
    pub const fn ch(self, n: usize) -> CH {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <CH>::from_ptr(self.ptr.wrapping_add(0 + n * 192).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x3c0 - Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_WIGHT_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_WIGHT_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?"]
    #[inline(always)]
    pub fn ch_iter(self) -> crate::ArrayIter<CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 192, 5) }
    }
    #[doc = "0x3c0 - reserved"]
    #[inline(always)]
    pub const fn ahb_test(self) -> AHB_TEST {
        unsafe { <AHB_TEST>::from_ptr(self.ptr.wrapping_add(960).cast()) }
    }
    #[doc = "0x3c4 - reserved"]
    #[inline(always)]
    pub const fn pd_conf(self) -> PD_CONF {
        unsafe { <PD_CONF>::from_ptr(self.ptr.wrapping_add(964).cast()) }
    }
    #[doc = "0x3c8 - MISC register"]
    #[inline(always)]
    pub const fn misc_conf(self) -> MISC_CONF {
        unsafe { <MISC_CONF>::from_ptr(self.ptr.wrapping_add(968).cast()) }
    }
    #[doc = "0x3cc..0x3e0 - Receive L2 FIFO depth of Rx channel 0"]
    #[inline(always)]
    pub const fn in_sram_size_ch(self, n: usize) -> IN_SRAM_SIZE_CH {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <IN_SRAM_SIZE_CH>::from_ptr(self.ptr.wrapping_add(972 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3cc..0x3e0 - Receive L2 FIFO depth of Rx channel 0"]
    #[inline(always)]
    pub fn in_sram_size_ch_iter(self) -> crate::ArrayIter<IN_SRAM_SIZE_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(972), 8, 5) }
    }
    #[doc = "0x3d0..0x3e4 - Transmit L2 FIFO depth of Tx channel 0"]
    #[inline(always)]
    pub const fn out_sram_size_ch(self, n: usize) -> OUT_SRAM_SIZE_CH {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <OUT_SRAM_SIZE_CH>::from_ptr(self.ptr.wrapping_add(976 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x3d0..0x3e4 - Transmit L2 FIFO depth of Tx channel 0"]
    #[inline(always)]
    pub fn out_sram_size_ch_iter(self) -> crate::ArrayIter<OUT_SRAM_SIZE_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(976), 8, 5) }
    }
    #[doc = "0x3f4 - Reject address accessing external RAM"]
    #[inline(always)]
    pub const fn extmem_reject_addr(self) -> EXTMEM_REJECT_ADDR {
        unsafe { <EXTMEM_REJECT_ADDR>::from_ptr(self.ptr.wrapping_add(1012).cast()) }
    }
    #[doc = "0x3f8 - Reject status accessing external RAM"]
    #[inline(always)]
    pub const fn extmem_reject_st(self) -> EXTMEM_REJECT_ST {
        unsafe { <EXTMEM_REJECT_ST>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - Raw interrupt status of external RAM permission"]
    #[inline(always)]
    pub const fn extmem_reject_int_raw(self) -> EXTMEM_REJECT_INT_RAW {
        unsafe { <EXTMEM_REJECT_INT_RAW>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
    #[doc = "0x400 - Masked interrupt status of external RAM permission"]
    #[inline(always)]
    pub const fn extmem_reject_int_st(self) -> EXTMEM_REJECT_INT_ST {
        unsafe { <EXTMEM_REJECT_INT_ST>::from_ptr(self.ptr.wrapping_add(1024).cast()) }
    }
    #[doc = "0x404 - Interrupt enable bits of external RAM permission"]
    #[inline(always)]
    pub const fn extmem_reject_int_ena(self) -> EXTMEM_REJECT_INT_ENA {
        unsafe { <EXTMEM_REJECT_INT_ENA>::from_ptr(self.ptr.wrapping_add(1028).cast()) }
    }
    #[doc = "0x408 - Interrupt clear bits of external RAM permission"]
    #[inline(always)]
    pub const fn extmem_reject_int_clr(self) -> EXTMEM_REJECT_INT_CLR {
        unsafe { <EXTMEM_REJECT_INT_CLR>::from_ptr(self.ptr.wrapping_add(1032).cast()) }
    }
    #[doc = "0x40c - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1036).cast()) }
    }
}
#[doc = "Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_WIGHT_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_WIGHT_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?"]
pub use self::ch::CH;
#[doc = r"Cluster"]
#[doc = "Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_WIGHT_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_WIGHT_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?"]
pub mod ch;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](ahb_test::R), [`W`](ahb_test::W)."]
pub type AHB_TEST = crate::Reg<ahb_test::AHB_TEST_SPEC>;
#[doc = "reserved"]
pub mod ahb_test;
#[doc = "reserved\n\nRead-write, reset value `0x20`. Fields: [`R`](pd_conf::R), [`W`](pd_conf::W)."]
pub type PD_CONF = crate::Reg<pd_conf::PD_CONF_SPEC>;
#[doc = "reserved"]
pub mod pd_conf;
#[doc = "MISC register\n\nRead-write, reset value `0`. Fields: [`R`](misc_conf::R), [`W`](misc_conf::W)."]
pub type MISC_CONF = crate::Reg<misc_conf::MISC_CONF_SPEC>;
#[doc = "MISC register"]
pub mod misc_conf;
#[doc = "Receive L2 FIFO depth of Rx channel 0\n\nRead-write, reset value `0x0e`. Fields: [`R`](in_sram_size_ch::R), [`W`](in_sram_size_ch::W)."]
pub type IN_SRAM_SIZE_CH = crate::Reg<in_sram_size_ch::IN_SRAM_SIZE_CH_SPEC>;
#[doc = "Receive L2 FIFO depth of Rx channel 0"]
pub mod in_sram_size_ch;
#[doc = "Transmit L2 FIFO depth of Tx channel 0\n\nRead-write, reset value `0x0e`. Fields: [`R`](out_sram_size_ch::R), [`W`](out_sram_size_ch::W)."]
pub type OUT_SRAM_SIZE_CH = crate::Reg<out_sram_size_ch::OUT_SRAM_SIZE_CH_SPEC>;
#[doc = "Transmit L2 FIFO depth of Tx channel 0"]
pub mod out_sram_size_ch;
#[doc = "Reject address accessing external RAM\n\nRead-only, reset value `0`. Fields: [`R`](extmem_reject_addr::R)."]
pub type EXTMEM_REJECT_ADDR = crate::Reg<extmem_reject_addr::EXTMEM_REJECT_ADDR_SPEC>;
#[doc = "Reject address accessing external RAM"]
pub mod extmem_reject_addr;
#[doc = "Reject status accessing external RAM\n\nRead-only, reset value `0`. Fields: [`R`](extmem_reject_st::R)."]
pub type EXTMEM_REJECT_ST = crate::Reg<extmem_reject_st::EXTMEM_REJECT_ST_SPEC>;
#[doc = "Reject status accessing external RAM"]
pub mod extmem_reject_st;
#[doc = "Raw interrupt status of external RAM permission\n\nRead-write, reset value `0`. Fields: [`R`](extmem_reject_int_raw::R), [`W`](extmem_reject_int_raw::W)."]
pub type EXTMEM_REJECT_INT_RAW = crate::Reg<extmem_reject_int_raw::EXTMEM_REJECT_INT_RAW_SPEC>;
#[doc = "Raw interrupt status of external RAM permission"]
pub mod extmem_reject_int_raw;
#[doc = "Masked interrupt status of external RAM permission\n\nRead-only, reset value `0`. Fields: [`R`](extmem_reject_int_st::R)."]
pub type EXTMEM_REJECT_INT_ST = crate::Reg<extmem_reject_int_st::EXTMEM_REJECT_INT_ST_SPEC>;
#[doc = "Masked interrupt status of external RAM permission"]
pub mod extmem_reject_int_st;
#[doc = "Interrupt enable bits of external RAM permission\n\nRead-write, reset value `0`. Fields: [`R`](extmem_reject_int_ena::R), [`W`](extmem_reject_int_ena::W)."]
pub type EXTMEM_REJECT_INT_ENA = crate::Reg<extmem_reject_int_ena::EXTMEM_REJECT_INT_ENA_SPEC>;
#[doc = "Interrupt enable bits of external RAM permission"]
pub mod extmem_reject_int_ena;
#[doc = "Interrupt clear bits of external RAM permission\n\nWrite-only, reset value `0`. Fields: [`W`](extmem_reject_int_clr::W)."]
pub type EXTMEM_REJECT_INT_CLR = crate::Reg<extmem_reject_int_clr::EXTMEM_REJECT_INT_CLR_SPEC>;
#[doc = "Interrupt clear bits of external RAM permission"]
pub mod extmem_reject_int_clr;
pub use crate::aes::{date, DATE};
