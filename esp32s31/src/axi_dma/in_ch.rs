#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster IN_CH%s, containing IN_INT_RAW_CH?, IN_INT_ST_CH?, IN_INT_ENA_CH?, IN_INT_CLR_CH?, IN_CONF0_CH?, IN_CONF1_CH?, INFIFO_STATUS_CH?, IN_POP_CH?, IN_LINK1_CH?, IN_LINK2_CH?, IN_STATE_CH?, IN_SUC_EOF_DES_ADDR_CH?, IN_ERR_EOF_DES_ADDR_CH?, IN_DSCR_CH?, IN_DSCR_BF0_CH?, IN_DSCR_BF1_CH?, IN_PRI_CH?, IN_PERI_SEL_CH?, IN_CRC_INIT_DATA_CH?, RX_CRC_WIDTH_CH?, IN_CRC_CLEAR_CH?, IN_CRC_FINAL_RESULT_CH?, RX_CRC_EN_WR_DATA_CH?, RX_CRC_EN_ADDR_CH?, RX_CRC_DATA_EN_WR_DATA_CH?, RX_CRC_DATA_EN_ADDR_CH?"]
pub struct IN_CH {
    ptr: *mut u8,
}
unsafe impl Send for IN_CH {}
unsafe impl crate::FromPtr for IN_CH {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl IN_CH {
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
    #[doc = "0x00..0x10 - Cluster IN_INT, containing IN_INT_RAW, IN_INT_ST, IN_INT_ENA, IN_INT_CLR"]
    #[inline(always)]
    pub const fn in_int(self) -> IN_INT {
        unsafe { <IN_INT>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x10 - Configure 0 register of Rx channel 0"]
    #[inline(always)]
    pub const fn in_conf0(self) -> IN_CONF0 {
        unsafe { <IN_CONF0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Configure 1 register of Rx channel 0"]
    #[inline(always)]
    pub const fn in_conf1(self) -> IN_CONF1 {
        unsafe { <IN_CONF1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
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
    pub const fn in_link1(self) -> IN_LINK1 {
        unsafe { <IN_LINK1>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Link descriptor configure and control register of Rx channel 0"]
    #[inline(always)]
    pub const fn in_link2(self) -> IN_LINK2 {
        unsafe { <IN_LINK2>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Receive status of Rx channel 0"]
    #[inline(always)]
    pub const fn in_state(self) -> IN_STATE {
        unsafe { <IN_STATE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Inlink descriptor address when EOF occurs of Rx channel 0"]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr(self) -> IN_SUC_EOF_DES_ADDR {
        unsafe { <IN_SUC_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Inlink descriptor address when errors occur of Rx channel 0"]
    #[inline(always)]
    pub const fn in_err_eof_des_addr(self) -> IN_ERR_EOF_DES_ADDR {
        unsafe { <IN_ERR_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Current inlink descriptor address of Rx channel 0"]
    #[inline(always)]
    pub const fn in_dscr(self) -> IN_DSCR {
        unsafe { <IN_DSCR>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - The last inlink descriptor address of Rx channel 0"]
    #[inline(always)]
    pub const fn in_dscr_bf0(self) -> IN_DSCR_BF0 {
        unsafe { <IN_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - The second-to-last inlink descriptor address of Rx channel 0"]
    #[inline(always)]
    pub const fn in_dscr_bf1(self) -> IN_DSCR_BF1 {
        unsafe { <IN_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Priority register of Rx channel 0"]
    #[inline(always)]
    pub const fn in_pri(self) -> IN_PRI {
        unsafe { <IN_PRI>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Peripheral selection of Rx channel 0"]
    #[inline(always)]
    pub const fn in_peri_sel(self) -> IN_PERI_SEL {
        unsafe { <IN_PERI_SEL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48..0x68 - Cluster CRC, containing IN_CRC_INIT_DATA, RX_CRC_WIDTH, IN_CRC_CLEAR, IN_CRC_FINAL_RESULT, RX_CRC_EN_WR_DATA, RX_CRC_EN_ADDR, RX_CRC_DATA_EN_WR_DATA, RX_CRC_DATA_EN_ADDR"]
    #[inline(always)]
    pub const fn crc(self) -> CRC {
        unsafe { <CRC>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
}
#[doc = "Cluster IN_INT, containing IN_INT_RAW, IN_INT_ST, IN_INT_ENA, IN_INT_CLR"]
pub use self::in_int::IN_INT;
#[doc = r"Cluster"]
#[doc = "Cluster IN_INT, containing IN_INT_RAW, IN_INT_ST, IN_INT_ENA, IN_INT_CLR"]
pub mod in_int;
#[doc = "Configure 0 register of Rx channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_conf0::R), [`W`](in_conf0::W)."]
pub type IN_CONF0 = crate::Reg<in_conf0::IN_CONF0_SPEC>;
#[doc = "Configure 0 register of Rx channel 0"]
pub mod in_conf0;
#[doc = "Configure 1 register of Rx channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_conf1::R), [`W`](in_conf1::W)."]
pub type IN_CONF1 = crate::Reg<in_conf1::IN_CONF1_SPEC>;
#[doc = "Configure 1 register of Rx channel 0"]
pub mod in_conf1;
#[doc = "Receive FIFO status of Rx channel 0\n\nRead-only, reset value `0x8803`. Fields: [`R`](infifo_status::R)."]
pub type INFIFO_STATUS = crate::Reg<infifo_status::INFIFO_STATUS_SPEC>;
#[doc = "Receive FIFO status of Rx channel 0"]
pub mod infifo_status;
#[doc = "Pop control register of Rx channel 0\n\nRead-write, reset value `0x0800`. Fields: [`R`](in_pop::R), [`W`](in_pop::W)."]
pub type IN_POP = crate::Reg<in_pop::IN_POP_SPEC>;
#[doc = "Pop control register of Rx channel 0"]
pub mod in_pop;
#[doc = "Link descriptor configure and control register of Rx channel 0\n\nRead-write, reset value `0x11`. Fields: [`R`](in_link1::R), [`W`](in_link1::W)."]
pub type IN_LINK1 = crate::Reg<in_link1::IN_LINK1_SPEC>;
#[doc = "Link descriptor configure and control register of Rx channel 0"]
pub mod in_link1;
#[doc = "Link descriptor configure and control register of Rx channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_link2::R), [`W`](in_link2::W)."]
pub type IN_LINK2 = crate::Reg<in_link2::IN_LINK2_SPEC>;
#[doc = "Link descriptor configure and control register of Rx channel 0"]
pub mod in_link2;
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
#[doc = "Priority register of Rx channel 0\n\nRead-write, reset value `0`. Fields: [`R`](in_pri::R), [`W`](in_pri::W)."]
pub type IN_PRI = crate::Reg<in_pri::IN_PRI_SPEC>;
#[doc = "Priority register of Rx channel 0"]
pub mod in_pri;
#[doc = "Peripheral selection of Rx channel 0\n\nRead-write, reset value `0x3f`. Fields: [`R`](in_peri_sel::R), [`W`](in_peri_sel::W)."]
pub type IN_PERI_SEL = crate::Reg<in_peri_sel::IN_PERI_SEL_SPEC>;
#[doc = "Peripheral selection of Rx channel 0"]
pub mod in_peri_sel;
#[doc = "Cluster CRC, containing IN_CRC_INIT_DATA, RX_CRC_WIDTH, IN_CRC_CLEAR, IN_CRC_FINAL_RESULT, RX_CRC_EN_WR_DATA, RX_CRC_EN_ADDR, RX_CRC_DATA_EN_WR_DATA, RX_CRC_DATA_EN_ADDR"]
pub use self::crc::CRC;
#[doc = r"Cluster"]
#[doc = "Cluster CRC, containing IN_CRC_INIT_DATA, RX_CRC_WIDTH, IN_CRC_CLEAR, IN_CRC_FINAL_RESULT, RX_CRC_EN_WR_DATA, RX_CRC_EN_ADDR, RX_CRC_DATA_EN_WR_DATA, RX_CRC_DATA_EN_ADDR"]
pub mod crc;
