#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CH%s, containing IN_CONF0_CH?, IN_CONF1_CH?, IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_WIGHT_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_WIGHT_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?"]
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
    #[doc = "0x00 - Configure 0 register of Rx channel 0"]
    #[inline(always)]
    pub const fn in_conf0(self) -> IN_CONF0 {
        unsafe { <IN_CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Configure 1 register of Rx channel 0"]
    #[inline(always)]
    pub const fn in_conf1(self) -> IN_CONF1 {
        unsafe { <IN_CONF1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08..0x18 - Cluster IN_INT, containing IN_INT_RAW, IN_INT_ST, IN_INT_ENA, IN_INT_CLR"]
    #[inline(always)]
    pub const fn in_int(self) -> IN_INT {
        unsafe { <IN_INT>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x18 - Receive FIFO status of Rx channel 0"]
    #[inline(always)]
    pub const fn infifo_status(self) -> INFIFO_STATUS {
        unsafe { <INFIFO_STATUS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Pop control register of Rx channel 0"]
    #[inline(always)]
    pub const fn in_pop(self) -> IN_POP {
        unsafe { <IN_POP>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Link descriptor configure and control register of Rx channel 0"]
    #[inline(always)]
    pub const fn in_link(self) -> IN_LINK {
        unsafe { <IN_LINK>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Receive status of Rx channel 0"]
    #[inline(always)]
    pub const fn in_state(self) -> IN_STATE {
        unsafe { <IN_STATE>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Inlink descriptor address when EOF occurs of Rx channel 0"]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr(self) -> IN_SUC_EOF_DES_ADDR {
        unsafe { <IN_SUC_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Inlink descriptor address when errors occur of Rx channel 0"]
    #[inline(always)]
    pub const fn in_err_eof_des_addr(self) -> IN_ERR_EOF_DES_ADDR {
        unsafe { <IN_ERR_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Current inlink descriptor address of Rx channel 0"]
    #[inline(always)]
    pub const fn in_dscr(self) -> IN_DSCR {
        unsafe { <IN_DSCR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - The last inlink descriptor address of Rx channel 0"]
    #[inline(always)]
    pub const fn in_dscr_bf0(self) -> IN_DSCR_BF0 {
        unsafe { <IN_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - The second-to-last inlink descriptor address of Rx channel 0"]
    #[inline(always)]
    pub const fn in_dscr_bf1(self) -> IN_DSCR_BF1 {
        unsafe { <IN_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Weight register of Rx channel 0"]
    #[inline(always)]
    pub const fn in_wight(self) -> IN_WIGHT {
        unsafe { <IN_WIGHT>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x44 - Priority register of Rx channel 0"]
    #[inline(always)]
    pub const fn in_pri(self) -> IN_PRI {
        unsafe { <IN_PRI>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Peripheral selection of Rx channel 0"]
    #[inline(always)]
    pub const fn in_peri_sel(self) -> IN_PERI_SEL {
        unsafe { <IN_PERI_SEL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x60 - Configure 0 register of Tx channel 0"]
    #[inline(always)]
    pub const fn out_conf0(self) -> OUT_CONF0 {
        unsafe { <OUT_CONF0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Configure 1 register of Tx channel 0"]
    #[inline(always)]
    pub const fn out_conf1(self) -> OUT_CONF1 {
        unsafe { <OUT_CONF1>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68..0x78 - Cluster OUT_INT, containing OUT_INT_RAW, OUT_INT_ST, OUT_INT_ENA, OUT_INT_CLR"]
    #[inline(always)]
    pub const fn out_int(self) -> OUT_INT {
        unsafe { <OUT_INT>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x78 - Transmit FIFO status of Tx channel 0"]
    #[inline(always)]
    pub const fn outfifo_status(self) -> OUTFIFO_STATUS {
        unsafe { <OUTFIFO_STATUS>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Push control register of Rx channel 0"]
    #[inline(always)]
    pub const fn out_push(self) -> OUT_PUSH {
        unsafe { <OUT_PUSH>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Link descriptor configure and control register of Tx channel 0"]
    #[inline(always)]
    pub const fn out_link(self) -> OUT_LINK {
        unsafe { <OUT_LINK>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Transmit status of Tx channel 0"]
    #[inline(always)]
    pub const fn out_state(self) -> OUT_STATE {
        unsafe { <OUT_STATE>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Outlink descriptor address when EOF occurs of Tx channel 0"]
    #[inline(always)]
    pub const fn out_eof_des_addr(self) -> OUT_EOF_DES_ADDR {
        unsafe { <OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - The last outlink descriptor address when EOF occurs of Tx channel 0"]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr(self) -> OUT_EOF_BFR_DES_ADDR {
        unsafe { <OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Current inlink descriptor address of Tx channel 0"]
    #[inline(always)]
    pub const fn out_dscr(self) -> OUT_DSCR {
        unsafe { <OUT_DSCR>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - The last inlink descriptor address of Tx channel 0"]
    #[inline(always)]
    pub const fn out_dscr_bf0(self) -> OUT_DSCR_BF0 {
        unsafe { <OUT_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - The second-to-last inlink descriptor address of Tx channel 0"]
    #[inline(always)]
    pub const fn out_dscr_bf1(self) -> OUT_DSCR_BF1 {
        unsafe { <OUT_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Weight register of Rx channel 0"]
    #[inline(always)]
    pub const fn out_wight(self) -> OUT_WIGHT {
        unsafe { <OUT_WIGHT>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa4 - Priority register of Tx channel 0."]
    #[inline(always)]
    pub const fn out_pri(self) -> OUT_PRI {
        unsafe { <OUT_PRI>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Peripheral selection of Tx channel 0"]
    #[inline(always)]
    pub const fn out_peri_sel(self) -> OUT_PERI_SEL {
        unsafe { <OUT_PERI_SEL>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
}
#[doc = "Configure 0 register of Rx channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_conf0::R), [`W`](in_conf0::W)."]
pub type IN_CONF0 = crate::Reg<in_conf0::IN_CONF0_SPEC>;
#[doc = "Configure 0 register of Rx channel 0"]
pub mod in_conf0;
#[doc = "Configure 1 register of Rx channel 0\n\nRead-write, reset value `0x0c`. Fields: [`R`](in_conf1::R), [`W`](in_conf1::W)."]
pub type IN_CONF1 = crate::Reg<in_conf1::IN_CONF1_SPEC>;
#[doc = "Configure 1 register of Rx channel 0"]
pub mod in_conf1;
#[doc = "Cluster IN_INT, containing IN_INT_RAW, IN_INT_ST, IN_INT_ENA, IN_INT_CLR"]
pub use self::in_int::IN_INT;
#[doc = r"Cluster"]
#[doc = "Cluster IN_INT, containing IN_INT_RAW, IN_INT_ST, IN_INT_ENA, IN_INT_CLR"]
pub mod in_int;
#[doc = "Receive FIFO status of Rx channel 0\n\nRead-only, reset value `0x0f00_003a`. Fields: [`R`](infifo_status::R)."]
pub type INFIFO_STATUS = crate::Reg<infifo_status::INFIFO_STATUS_SPEC>;
#[doc = "Receive FIFO status of Rx channel 0"]
pub mod infifo_status;
#[doc = "Pop control register of Rx channel 0\n\nRead-write, reset value `0x0800`. Fields: [`R`](in_pop::R), [`W`](in_pop::W)."]
pub type IN_POP = crate::Reg<in_pop::IN_POP_SPEC>;
#[doc = "Pop control register of Rx channel 0"]
pub mod in_pop;
#[doc = "Link descriptor configure and control register of Rx channel 0\n\nRead-write, reset value `0x0110_0000`. Fields: [`R`](in_link::R), [`W`](in_link::W)."]
pub type IN_LINK = crate::Reg<in_link::IN_LINK_SPEC>;
#[doc = "Link descriptor configure and control register of Rx channel 0"]
pub mod in_link;
#[doc = "Receive status of Rx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_state::R)."]
pub type IN_STATE = crate::Reg<in_state::IN_STATE_SPEC>;
#[doc = "Receive status of Rx channel 0"]
pub mod in_state;
#[doc = "Inlink descriptor address when EOF occurs of Rx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_suc_eof_des_addr::R)."]
pub type IN_SUC_EOF_DES_ADDR = crate::Reg<in_suc_eof_des_addr::IN_SUC_EOF_DES_ADDR_SPEC>;
#[doc = "Inlink descriptor address when EOF occurs of Rx channel 0"]
pub mod in_suc_eof_des_addr;
#[doc = "Inlink descriptor address when errors occur of Rx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_err_eof_des_addr::R)."]
pub type IN_ERR_EOF_DES_ADDR = crate::Reg<in_err_eof_des_addr::IN_ERR_EOF_DES_ADDR_SPEC>;
#[doc = "Inlink descriptor address when errors occur of Rx channel 0"]
pub mod in_err_eof_des_addr;
#[doc = "Current inlink descriptor address of Rx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr::R)."]
pub type IN_DSCR = crate::Reg<in_dscr::IN_DSCR_SPEC>;
#[doc = "Current inlink descriptor address of Rx channel 0"]
pub mod in_dscr;
#[doc = "The last inlink descriptor address of Rx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr_bf0::R)."]
pub type IN_DSCR_BF0 = crate::Reg<in_dscr_bf0::IN_DSCR_BF0_SPEC>;
#[doc = "The last inlink descriptor address of Rx channel 0"]
pub mod in_dscr_bf0;
#[doc = "The second-to-last inlink descriptor address of Rx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](in_dscr_bf1::R)."]
pub type IN_DSCR_BF1 = crate::Reg<in_dscr_bf1::IN_DSCR_BF1_SPEC>;
#[doc = "The second-to-last inlink descriptor address of Rx channel 0"]
pub mod in_dscr_bf1;
#[doc = "Weight register of Rx channel 0\n\nRead-write, reset value `0x0f00`. Fields: [`R`](in_wight::R), [`W`](in_wight::W)."]
pub type IN_WIGHT = crate::Reg<in_wight::IN_WIGHT_SPEC>;
#[doc = "Weight register of Rx channel 0"]
pub mod in_wight;
#[doc = "Priority register of Rx channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_pri::R), [`W`](in_pri::W)."]
pub type IN_PRI = crate::Reg<in_pri::IN_PRI_SPEC>;
#[doc = "Priority register of Rx channel 0"]
pub mod in_pri;
#[doc = "Peripheral selection of Rx channel 0\n\nRead-write, reset value `0x3f`. Fields: [`R`](in_peri_sel::R), [`W`](in_peri_sel::W)."]
pub type IN_PERI_SEL = crate::Reg<in_peri_sel::IN_PERI_SEL_SPEC>;
#[doc = "Peripheral selection of Rx channel 0"]
pub mod in_peri_sel;
#[doc = "Configure 0 register of Tx channel 0\n\nRead-write, reset value `0x08`. Fields: [`R`](out_conf0::R), [`W`](out_conf0::W)."]
pub type OUT_CONF0 = crate::Reg<out_conf0::OUT_CONF0_SPEC>;
#[doc = "Configure 0 register of Tx channel 0"]
pub mod out_conf0;
#[doc = "Configure 1 register of Tx channel 0\n\nRead-write, reset value `0`. Fields: [`R`](out_conf1::R), [`W`](out_conf1::W)."]
pub type OUT_CONF1 = crate::Reg<out_conf1::OUT_CONF1_SPEC>;
#[doc = "Configure 1 register of Tx channel 0"]
pub mod out_conf1;
#[doc = "Cluster OUT_INT, containing OUT_INT_RAW, OUT_INT_ST, OUT_INT_ENA, OUT_INT_CLR"]
pub use self::out_int::OUT_INT;
#[doc = r"Cluster"]
#[doc = "Cluster OUT_INT, containing OUT_INT_RAW, OUT_INT_ST, OUT_INT_ENA, OUT_INT_CLR"]
pub mod out_int;
#[doc = "Transmit FIFO status of Tx channel 0\n\nRead-only, reset value `0x0780_002a`. Fields: [`R`](outfifo_status::R)."]
pub type OUTFIFO_STATUS = crate::Reg<outfifo_status::OUTFIFO_STATUS_SPEC>;
#[doc = "Transmit FIFO status of Tx channel 0"]
pub mod outfifo_status;
#[doc = "Push control register of Rx channel 0\n\nRead-write, reset value `0`. Fields: [`R`](out_push::R), [`W`](out_push::W)."]
pub type OUT_PUSH = crate::Reg<out_push::OUT_PUSH_SPEC>;
#[doc = "Push control register of Rx channel 0"]
pub mod out_push;
#[doc = "Link descriptor configure and control register of Tx channel 0\n\nRead-write, reset value `0x0080_0000`. Fields: [`R`](out_link::R), [`W`](out_link::W)."]
pub type OUT_LINK = crate::Reg<out_link::OUT_LINK_SPEC>;
#[doc = "Link descriptor configure and control register of Tx channel 0"]
pub mod out_link;
#[doc = "Transmit status of Tx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_state::R)."]
pub type OUT_STATE = crate::Reg<out_state::OUT_STATE_SPEC>;
#[doc = "Transmit status of Tx channel 0"]
pub mod out_state;
#[doc = "Outlink descriptor address when EOF occurs of Tx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_des_addr::R)."]
pub type OUT_EOF_DES_ADDR = crate::Reg<out_eof_des_addr::OUT_EOF_DES_ADDR_SPEC>;
#[doc = "Outlink descriptor address when EOF occurs of Tx channel 0"]
pub mod out_eof_des_addr;
#[doc = "The last outlink descriptor address when EOF occurs of Tx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_bfr_des_addr::R)."]
pub type OUT_EOF_BFR_DES_ADDR = crate::Reg<out_eof_bfr_des_addr::OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = "The last outlink descriptor address when EOF occurs of Tx channel 0"]
pub mod out_eof_bfr_des_addr;
#[doc = "Current inlink descriptor address of Tx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr::R)."]
pub type OUT_DSCR = crate::Reg<out_dscr::OUT_DSCR_SPEC>;
#[doc = "Current inlink descriptor address of Tx channel 0"]
pub mod out_dscr;
#[doc = "The last inlink descriptor address of Tx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_bf0::R)."]
pub type OUT_DSCR_BF0 = crate::Reg<out_dscr_bf0::OUT_DSCR_BF0_SPEC>;
#[doc = "The last inlink descriptor address of Tx channel 0"]
pub mod out_dscr_bf0;
#[doc = "The second-to-last inlink descriptor address of Tx channel 0\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_bf1::R)."]
pub type OUT_DSCR_BF1 = crate::Reg<out_dscr_bf1::OUT_DSCR_BF1_SPEC>;
#[doc = "The second-to-last inlink descriptor address of Tx channel 0"]
pub mod out_dscr_bf1;
#[doc = "Weight register of Rx channel 0\n\nRead-write, reset value `0x0f00`. Fields: [`R`](out_wight::R), [`W`](out_wight::W)."]
pub type OUT_WIGHT = crate::Reg<out_wight::OUT_WIGHT_SPEC>;
#[doc = "Weight register of Rx channel 0"]
pub mod out_wight;
#[doc = "Priority register of Tx channel 0.\n\nRead-write, reset value `0`. Fields: [`R`](out_pri::R), [`W`](out_pri::W)."]
pub type OUT_PRI = crate::Reg<out_pri::OUT_PRI_SPEC>;
#[doc = "Priority register of Tx channel 0."]
pub mod out_pri;
#[doc = "Peripheral selection of Tx channel 0\n\nRead-write, reset value `0x3f`. Fields: [`R`](out_peri_sel::R), [`W`](out_peri_sel::W)."]
pub type OUT_PERI_SEL = crate::Reg<out_peri_sel::OUT_PERI_SEL_SPEC>;
#[doc = "Peripheral selection of Tx channel 0"]
pub mod out_peri_sel;
