#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster IN_CH5, containing IN_CONF0_CH5, IN_CONF1_CH5, IN_CONF2_CH5, IN_CONF3_CH5, IN_INT_RAW_CH5, IN_INT_ENA_CH5, IN_INT_ST_CH5, IN_INT_CLR_CH5, INFIFO_STATUS_CH5, IN_POP_CH5, IN_STATE_CH5, IN_ARB_CH5, IN_FIFO_CNT_CH5, IN_POP_DATA_CNT_CH5, IN_XADDR_CH5, IN_BUF_HB_RCV_CH5"]
pub struct IN_CH5 {
    ptr: *mut u8,
}
unsafe impl Send for IN_CH5 {}
unsafe impl crate::FromPtr for IN_CH5 {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl IN_CH5 {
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
    #[doc = "0x00 - RX CH5 config0 register"]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - RX CH5 config1 register"]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - RX CH5 config2 register"]
    #[inline(always)]
    pub const fn conf2(self) -> CONF2 {
        unsafe { <CONF2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - RX CH5 config3 register"]
    #[inline(always)]
    pub const fn conf3(self) -> CONF3 {
        unsafe { <CONF3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - RX CH5 interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - RX CH5 interrupt ena register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - RX CH5 interrupt st register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - RX CH5 interrupt clr register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - RX CH5 INFIFO status register"]
    #[inline(always)]
    pub const fn fifo_status(self) -> FIFO_STATUS {
        unsafe { <FIFO_STATUS>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - RX CH5 INFIFO pop register"]
    #[inline(always)]
    pub const fn pop(self) -> POP {
        unsafe { <POP>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - RX CH5 state register"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x40 - RX CH5 arb register"]
    #[inline(always)]
    pub const fn arb(self) -> ARB {
        unsafe { <ARB>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x80 - rx CH5 fifo cnt register"]
    #[inline(always)]
    pub const fn fifo_cnt(self) -> FIFO_CNT {
        unsafe { <FIFO_CNT>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - rx CH5 pop data cnt register"]
    #[inline(always)]
    pub const fn pop_data_cnt(self) -> POP_DATA_CNT {
        unsafe { <POP_DATA_CNT>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - rx CH5 xaddr register"]
    #[inline(always)]
    pub const fn xaddr(self) -> XADDR {
        unsafe { <XADDR>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - rx CH5 buf len hb rcv register"]
    #[inline(always)]
    pub const fn buf_hb_rcv(self) -> BUF_HB_RCV {
        unsafe { <BUF_HB_RCV>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
}
#[doc = "RX CH5 config0 register\n\nRead-write, reset value `0`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "RX CH5 config0 register"]
pub mod conf0;
#[doc = "RX CH5 config1 register\n\nRead-write, reset value `0`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = "RX CH5 config1 register"]
pub mod conf1;
#[doc = "RX CH5 config2 register\n\nRead-write, reset value `0x3c00_7800`. Fields: [`R`](conf2::R), [`W`](conf2::W)."]
pub type CONF2 = crate::Reg<conf2::CONF2_SPEC>;
#[doc = "RX CH5 config2 register"]
pub mod conf2;
#[doc = "RX CH5 config3 register\n\nRead-write, reset value `0x0020_0100`. Fields: [`R`](conf3::R), [`W`](conf3::W)."]
pub type CONF3 = crate::Reg<conf3::CONF3_SPEC>;
#[doc = "RX CH5 config3 register"]
pub mod conf3;
#[doc = "RX CH5 interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "RX CH5 interrupt raw register"]
pub mod int_raw;
#[doc = "RX CH5 interrupt ena register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "RX CH5 interrupt ena register"]
pub mod int_ena;
#[doc = "RX CH5 interrupt st register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "RX CH5 interrupt st register"]
pub mod int_st;
#[doc = "RX CH5 interrupt clr register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "RX CH5 interrupt clr register"]
pub mod int_clr;
#[doc = "RX CH5 INFIFO status register\n\nRead-only, reset value `0x02`. Fields: [`R`](fifo_status::R)."]
pub type FIFO_STATUS = crate::Reg<fifo_status::FIFO_STATUS_SPEC>;
#[doc = "RX CH5 INFIFO status register"]
pub mod fifo_status;
#[doc = "RX CH5 INFIFO pop register\n\nRead-write, reset value `0x0400`. Fields: [`R`](pop::R), [`W`](pop::W)."]
pub type POP = crate::Reg<pop::POP_SPEC>;
#[doc = "RX CH5 INFIFO pop register"]
pub mod pop;
#[doc = "RX CH5 state register\n\nRead-only, reset value `0x08`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "RX CH5 state register"]
pub mod state;
#[doc = "RX CH5 arb register\n\nRead-write, reset value `0x41`. Fields: [`R`](arb::R), [`W`](arb::W)."]
pub type ARB = crate::Reg<arb::ARB_SPEC>;
#[doc = "RX CH5 arb register"]
pub mod arb;
#[doc = "rx CH5 fifo cnt register\n\nRead-only, reset value `0`. Fields: [`R`](fifo_cnt::R)."]
pub type FIFO_CNT = crate::Reg<fifo_cnt::FIFO_CNT_SPEC>;
#[doc = "rx CH5 fifo cnt register"]
pub mod fifo_cnt;
#[doc = "rx CH5 pop data cnt register\n\nRead-only, reset value `0xff`. Fields: [`R`](pop_data_cnt::R)."]
pub type POP_DATA_CNT = crate::Reg<pop_data_cnt::POP_DATA_CNT_SPEC>;
#[doc = "rx CH5 pop data cnt register"]
pub mod pop_data_cnt;
#[doc = "rx CH5 xaddr register\n\nRead-only, reset value `0`. Fields: [`R`](xaddr::R)."]
pub type XADDR = crate::Reg<xaddr::XADDR_SPEC>;
#[doc = "rx CH5 xaddr register"]
pub mod xaddr;
#[doc = "rx CH5 buf len hb rcv register\n\nRead-only, reset value `0`. Fields: [`R`](buf_hb_rcv::R)."]
pub type BUF_HB_RCV = crate::Reg<buf_hb_rcv::BUF_HB_RCV_SPEC>;
#[doc = "rx CH5 buf len hb rcv register"]
pub mod buf_hb_rcv;
