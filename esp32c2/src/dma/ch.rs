#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?"]
pub struct CH {
    ptr: *mut u8,
}
unsafe impl Send for CH {}
unsafe impl crate::FromPtr for CH {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CH {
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
    #[doc = "0x00 - DMA_IN_CONF0_CH0_REG."]
    #[inline(always)]
    pub const fn in_conf0(self) -> IN_CONF0 {
        unsafe { <IN_CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - DMA_IN_CONF1_CH0_REG."]
    #[inline(always)]
    pub const fn in_conf1(self) -> IN_CONF1 {
        unsafe { <IN_CONF1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - DMA_INFIFO_STATUS_CH0_REG."]
    #[inline(always)]
    pub const fn infifo_status(self) -> INFIFO_STATUS {
        unsafe { <INFIFO_STATUS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - DMA_IN_POP_CH0_REG."]
    #[inline(always)]
    pub const fn in_pop(self) -> IN_POP {
        unsafe { <IN_POP>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - DMA_IN_LINK_CH0_REG."]
    #[inline(always)]
    pub const fn in_link(self) -> IN_LINK {
        unsafe { <IN_LINK>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - DMA_IN_STATE_CH0_REG."]
    #[inline(always)]
    pub const fn in_state(self) -> IN_STATE {
        unsafe { <IN_STATE>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - DMA_IN_SUC_EOF_DES_ADDR_CH0_REG."]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr(self) -> IN_SUC_EOF_DES_ADDR {
        unsafe { <IN_SUC_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - DMA_IN_ERR_EOF_DES_ADDR_CH0_REG."]
    #[inline(always)]
    pub const fn in_err_eof_des_addr(self) -> IN_ERR_EOF_DES_ADDR {
        unsafe { <IN_ERR_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - DMA_IN_DSCR_CH0_REG."]
    #[inline(always)]
    pub const fn in_dscr(self) -> IN_DSCR {
        unsafe { <IN_DSCR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - DMA_IN_DSCR_BF0_CH0_REG."]
    #[inline(always)]
    pub const fn in_dscr_bf0(self) -> IN_DSCR_BF0 {
        unsafe { <IN_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - DMA_IN_DSCR_BF1_CH0_REG."]
    #[inline(always)]
    pub const fn in_dscr_bf1(self) -> IN_DSCR_BF1 {
        unsafe { <IN_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - DMA_IN_PRI_CH0_REG."]
    #[inline(always)]
    pub const fn in_pri(self) -> IN_PRI {
        unsafe { <IN_PRI>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - DMA_IN_PERI_SEL_CH0_REG."]
    #[inline(always)]
    pub const fn in_peri_sel(self) -> IN_PERI_SEL {
        unsafe { <IN_PERI_SEL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x60 - DMA_OUT_CONF0_CH0_REG."]
    #[inline(always)]
    pub const fn out_conf0(self) -> OUT_CONF0 {
        unsafe { <OUT_CONF0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - DMA_OUT_CONF1_CH0_REG."]
    #[inline(always)]
    pub const fn out_conf1(self) -> OUT_CONF1 {
        unsafe { <OUT_CONF1>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - DMA_OUTFIFO_STATUS_CH0_REG."]
    #[inline(always)]
    pub const fn outfifo_status(self) -> OUTFIFO_STATUS {
        unsafe { <OUTFIFO_STATUS>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - DMA_OUT_PUSH_CH0_REG."]
    #[inline(always)]
    pub const fn out_push(self) -> OUT_PUSH {
        unsafe { <OUT_PUSH>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - DMA_OUT_LINK_CH0_REG."]
    #[inline(always)]
    pub const fn out_link(self) -> OUT_LINK {
        unsafe { <OUT_LINK>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - DMA_OUT_STATE_CH0_REG."]
    #[inline(always)]
    pub const fn out_state(self) -> OUT_STATE {
        unsafe { <OUT_STATE>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - DMA_OUT_EOF_DES_ADDR_CH0_REG."]
    #[inline(always)]
    pub const fn out_eof_des_addr(self) -> OUT_EOF_DES_ADDR {
        unsafe { <OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - DMA_OUT_EOF_BFR_DES_ADDR_CH0_REG."]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr(self) -> OUT_EOF_BFR_DES_ADDR {
        unsafe { <OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - DMA_OUT_DSCR_CH0_REG."]
    #[inline(always)]
    pub const fn out_dscr(self) -> OUT_DSCR {
        unsafe { <OUT_DSCR>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - DMA_OUT_DSCR_BF0_CH0_REG."]
    #[inline(always)]
    pub const fn out_dscr_bf0(self) -> OUT_DSCR_BF0 {
        unsafe { <OUT_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - DMA_OUT_DSCR_BF1_CH0_REG."]
    #[inline(always)]
    pub const fn out_dscr_bf1(self) -> OUT_DSCR_BF1 {
        unsafe { <OUT_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - DMA_OUT_PRI_CH0_REG."]
    #[inline(always)]
    pub const fn out_pri(self) -> OUT_PRI {
        unsafe { <OUT_PRI>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - DMA_OUT_PERI_SEL_CH0_REG."]
    #[inline(always)]
    pub const fn out_peri_sel(self) -> OUT_PERI_SEL {
        unsafe { <OUT_PERI_SEL>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
}
#[doc = "DMA_IN_CONF0_CH0_REG.\n\nRead-write, reset value `0`. Fields: [`R`](in_conf0::R), [`W`](in_conf0::W)."]
pub type IN_CONF0 = crate::Reg<in_conf0::IN_CONF0_SPEC>;
#[doc = "DMA_IN_CONF0_CH0_REG."]
pub mod in_conf0;
#[doc = "DMA_IN_CONF1_CH0_REG.\n\nRead-write, reset value `0`. Fields: [`R`](in_conf1::R), [`W`](in_conf1::W)."]
pub type IN_CONF1 = crate::Reg<in_conf1::IN_CONF1_SPEC>;
#[doc = "DMA_IN_CONF1_CH0_REG."]
pub mod in_conf1;
#[doc = "DMA_INFIFO_STATUS_CH0_REG.\n\nRead-only, reset value `0x0780_0003`. Fields: [`R`](infifo_status::R)."]
pub type INFIFO_STATUS = crate::Reg<infifo_status::INFIFO_STATUS_SPEC>;
#[doc = "DMA_INFIFO_STATUS_CH0_REG."]
pub mod infifo_status;
#[doc = "DMA_IN_POP_CH0_REG.\n\nRead-write, reset value `0x0800`. Fields: [`R`](in_pop::R), [`W`](in_pop::W)."]
pub type IN_POP = crate::Reg<in_pop::IN_POP_SPEC>;
#[doc = "DMA_IN_POP_CH0_REG."]
pub mod in_pop;
#[doc = "DMA_IN_LINK_CH0_REG.\n\nRead-write, reset value `0x0110_0000`. Fields: [`R`](in_link::R), [`W`](in_link::W)."]
pub type IN_LINK = crate::Reg<in_link::IN_LINK_SPEC>;
#[doc = "DMA_IN_LINK_CH0_REG."]
pub mod in_link;
#[doc = "DMA_IN_STATE_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](in_state::R)."]
pub type IN_STATE = crate::Reg<in_state::IN_STATE_SPEC>;
#[doc = "DMA_IN_STATE_CH0_REG."]
pub mod in_state;
#[doc = "DMA_IN_SUC_EOF_DES_ADDR_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](in_suc_eof_des_addr::R)."]
pub type IN_SUC_EOF_DES_ADDR = crate::Reg<in_suc_eof_des_addr::IN_SUC_EOF_DES_ADDR_SPEC>;
#[doc = "DMA_IN_SUC_EOF_DES_ADDR_CH0_REG."]
pub mod in_suc_eof_des_addr;
#[doc = "DMA_IN_ERR_EOF_DES_ADDR_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](in_err_eof_des_addr::R)."]
pub type IN_ERR_EOF_DES_ADDR = crate::Reg<in_err_eof_des_addr::IN_ERR_EOF_DES_ADDR_SPEC>;
#[doc = "DMA_IN_ERR_EOF_DES_ADDR_CH0_REG."]
pub mod in_err_eof_des_addr;
#[doc = "DMA_IN_DSCR_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr::R)."]
pub type IN_DSCR = crate::Reg<in_dscr::IN_DSCR_SPEC>;
#[doc = "DMA_IN_DSCR_CH0_REG."]
pub mod in_dscr;
#[doc = "DMA_IN_DSCR_BF0_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr_bf0::R)."]
pub type IN_DSCR_BF0 = crate::Reg<in_dscr_bf0::IN_DSCR_BF0_SPEC>;
#[doc = "DMA_IN_DSCR_BF0_CH0_REG."]
pub mod in_dscr_bf0;
#[doc = "DMA_IN_DSCR_BF1_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr_bf1::R)."]
pub type IN_DSCR_BF1 = crate::Reg<in_dscr_bf1::IN_DSCR_BF1_SPEC>;
#[doc = "DMA_IN_DSCR_BF1_CH0_REG."]
pub mod in_dscr_bf1;
#[doc = "DMA_IN_PRI_CH0_REG.\n\nRead-write, reset value `0`. Fields: [`R`](in_pri::R), [`W`](in_pri::W)."]
pub type IN_PRI = crate::Reg<in_pri::IN_PRI_SPEC>;
#[doc = "DMA_IN_PRI_CH0_REG."]
pub mod in_pri;
#[doc = "DMA_IN_PERI_SEL_CH0_REG.\n\nRead-write, reset value `0x3f`. Fields: [`R`](in_peri_sel::R), [`W`](in_peri_sel::W)."]
pub type IN_PERI_SEL = crate::Reg<in_peri_sel::IN_PERI_SEL_SPEC>;
#[doc = "DMA_IN_PERI_SEL_CH0_REG."]
pub mod in_peri_sel;
#[doc = "DMA_OUT_CONF0_CH0_REG.\n\nRead-write, reset value `0x08`. Fields: [`R`](out_conf0::R), [`W`](out_conf0::W)."]
pub type OUT_CONF0 = crate::Reg<out_conf0::OUT_CONF0_SPEC>;
#[doc = "DMA_OUT_CONF0_CH0_REG."]
pub mod out_conf0;
#[doc = "DMA_OUT_CONF1_CH0_REG.\n\nRead-write, reset value `0`. Fields: [`R`](out_conf1::R), [`W`](out_conf1::W)."]
pub type OUT_CONF1 = crate::Reg<out_conf1::OUT_CONF1_SPEC>;
#[doc = "DMA_OUT_CONF1_CH0_REG."]
pub mod out_conf1;
#[doc = "DMA_OUTFIFO_STATUS_CH0_REG.\n\nRead-only, reset value `0x0780_0002`. Fields: [`R`](outfifo_status::R)."]
pub type OUTFIFO_STATUS = crate::Reg<outfifo_status::OUTFIFO_STATUS_SPEC>;
#[doc = "DMA_OUTFIFO_STATUS_CH0_REG."]
pub mod outfifo_status;
#[doc = "DMA_OUT_PUSH_CH0_REG.\n\nRead-write, reset value `0`. Fields: [`R`](out_push::R), [`W`](out_push::W)."]
pub type OUT_PUSH = crate::Reg<out_push::OUT_PUSH_SPEC>;
#[doc = "DMA_OUT_PUSH_CH0_REG."]
pub mod out_push;
#[doc = "DMA_OUT_LINK_CH0_REG.\n\nRead-write, reset value `0x0080_0000`. Fields: [`R`](out_link::R), [`W`](out_link::W)."]
pub type OUT_LINK = crate::Reg<out_link::OUT_LINK_SPEC>;
#[doc = "DMA_OUT_LINK_CH0_REG."]
pub mod out_link;
#[doc = "DMA_OUT_STATE_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](out_state::R)."]
pub type OUT_STATE = crate::Reg<out_state::OUT_STATE_SPEC>;
#[doc = "DMA_OUT_STATE_CH0_REG."]
pub mod out_state;
#[doc = "DMA_OUT_EOF_DES_ADDR_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_des_addr::R)."]
pub type OUT_EOF_DES_ADDR = crate::Reg<out_eof_des_addr::OUT_EOF_DES_ADDR_SPEC>;
#[doc = "DMA_OUT_EOF_DES_ADDR_CH0_REG."]
pub mod out_eof_des_addr;
#[doc = "DMA_OUT_EOF_BFR_DES_ADDR_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_bfr_des_addr::R)."]
pub type OUT_EOF_BFR_DES_ADDR = crate::Reg<out_eof_bfr_des_addr::OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = "DMA_OUT_EOF_BFR_DES_ADDR_CH0_REG."]
pub mod out_eof_bfr_des_addr;
#[doc = "DMA_OUT_DSCR_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr::R)."]
pub type OUT_DSCR = crate::Reg<out_dscr::OUT_DSCR_SPEC>;
#[doc = "DMA_OUT_DSCR_CH0_REG."]
pub mod out_dscr;
#[doc = "DMA_OUT_DSCR_BF0_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_bf0::R)."]
pub type OUT_DSCR_BF0 = crate::Reg<out_dscr_bf0::OUT_DSCR_BF0_SPEC>;
#[doc = "DMA_OUT_DSCR_BF0_CH0_REG."]
pub mod out_dscr_bf0;
#[doc = "DMA_OUT_DSCR_BF1_CH0_REG.\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_bf1::R)."]
pub type OUT_DSCR_BF1 = crate::Reg<out_dscr_bf1::OUT_DSCR_BF1_SPEC>;
#[doc = "DMA_OUT_DSCR_BF1_CH0_REG."]
pub mod out_dscr_bf1;
#[doc = "DMA_OUT_PRI_CH0_REG.\n\nRead-write, reset value `0`. Fields: [`R`](out_pri::R), [`W`](out_pri::W)."]
pub type OUT_PRI = crate::Reg<out_pri::OUT_PRI_SPEC>;
#[doc = "DMA_OUT_PRI_CH0_REG."]
pub mod out_pri;
#[doc = "DMA_OUT_PERI_SEL_CH0_REG.\n\nRead-write, reset value `0x3f`. Fields: [`R`](out_peri_sel::R), [`W`](out_peri_sel::W)."]
pub type OUT_PERI_SEL = crate::Reg<out_peri_sel::OUT_PERI_SEL_SPEC>;
#[doc = "DMA_OUT_PERI_SEL_CH0_REG."]
pub mod out_peri_sel;
