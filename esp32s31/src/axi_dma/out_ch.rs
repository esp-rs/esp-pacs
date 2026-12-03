#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster OUT_CH%s, containing OUT_INT_RAW_CH?, OUT_INT_ST_CH?, OUT_INT_ENA_CH?, OUT_INT_CLR_CH?, OUT_CONF0_CH?, OUT_CONF1_CH?, OUTFIFO_STATUS_CH?, OUT_PUSH_CH?, OUT_LINK1_CH?, OUT_LINK2_CH?, OUT_STATE_CH?, OUT_EOF_DES_ADDR_CH?, OUT_EOF_BFR_DES_ADDR_CH?, OUT_DSCR_CH?, OUT_DSCR_BF0_CH?, OUT_DSCR_BF1_CH?, OUT_PRI_CH?, OUT_PERI_SEL_CH?, OUT_CRC_INIT_DATA_CH?, TX_CRC_WIDTH_CH?, OUT_CRC_CLEAR_CH?, OUT_CRC_FINAL_RESULT_CH?, TX_CRC_EN_WR_DATA_CH?, TX_CRC_EN_ADDR_CH?, TX_CRC_DATA_EN_WR_DATA_CH?, TX_CRC_DATA_EN_ADDR_CH?"]
pub struct OUT_CH {
    ptr: *mut u8,
}
unsafe impl Send for OUT_CH {}
unsafe impl crate::FromPtr for OUT_CH {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl OUT_CH {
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
    #[doc = "0x00..0x10 - Cluster OUT_INT, containing OUT_INT_RAW, OUT_INT_ST, OUT_INT_ENA, OUT_INT_CLR"]
    #[inline(always)]
    pub const fn out_int(self) -> OUT_INT {
        unsafe { <OUT_INT>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x10 - Configure 0 register of Tx channel0"]
    #[inline(always)]
    pub const fn out_conf0(self) -> OUT_CONF0 {
        unsafe { <OUT_CONF0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Configure 1 register of Tx channel0"]
    #[inline(always)]
    pub const fn out_conf1(self) -> OUT_CONF1 {
        unsafe { <OUT_CONF1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Transmit FIFO status of Tx channel0"]
    #[inline(always)]
    pub const fn outfifo_status(self) -> OUTFIFO_STATUS {
        unsafe { <OUTFIFO_STATUS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Push control register of Tx channel0"]
    #[inline(always)]
    pub const fn out_push(self) -> OUT_PUSH {
        unsafe { <OUT_PUSH>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Link descriptor configure and control register of Tx channel0"]
    #[inline(always)]
    pub const fn out_link1(self) -> OUT_LINK1 {
        unsafe { <OUT_LINK1>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Link descriptor configure and control register of Tx channel0"]
    #[inline(always)]
    pub const fn out_link2(self) -> OUT_LINK2 {
        unsafe { <OUT_LINK2>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Transmit status of Tx channel0"]
    #[inline(always)]
    pub const fn out_state(self) -> OUT_STATE {
        unsafe { <OUT_STATE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Outlink descriptor address when EOF occurs of Tx channel0"]
    #[inline(always)]
    pub const fn out_eof_des_addr(self) -> OUT_EOF_DES_ADDR {
        unsafe { <OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - The last outlink descriptor address when EOF occurs of Tx channel0"]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr(self) -> OUT_EOF_BFR_DES_ADDR {
        unsafe { <OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Current outlink descriptor address of Tx channel0"]
    #[inline(always)]
    pub const fn out_dscr(self) -> OUT_DSCR {
        unsafe { <OUT_DSCR>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - The last outlink descriptor address of Tx channel0"]
    #[inline(always)]
    pub const fn out_dscr_bf0(self) -> OUT_DSCR_BF0 {
        unsafe { <OUT_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - The second-to-last outlink descriptor address of Tx channel0"]
    #[inline(always)]
    pub const fn out_dscr_bf1(self) -> OUT_DSCR_BF1 {
        unsafe { <OUT_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Priority register of Tx channel0."]
    #[inline(always)]
    pub const fn out_pri(self) -> OUT_PRI {
        unsafe { <OUT_PRI>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Peripheral selection of Tx channel0"]
    #[inline(always)]
    pub const fn out_peri_sel(self) -> OUT_PERI_SEL {
        unsafe { <OUT_PERI_SEL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48..0x68 - Cluster CRC, containing OUT_CRC_INIT_DATA, TX_CRC_WIDTH, OUT_CRC_CLEAR, OUT_CRC_FINAL_RESULT, TX_CRC_EN_WR_DATA, TX_CRC_EN_ADDR, TX_CRC_DATA_EN_WR_DATA, TX_CRC_DATA_EN_ADDR"]
    #[inline(always)]
    pub const fn crc(self) -> CRC {
        unsafe { <CRC>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
}
#[doc = "Cluster OUT_INT, containing OUT_INT_RAW, OUT_INT_ST, OUT_INT_ENA, OUT_INT_CLR"]
pub use self::out_int::OUT_INT;
#[doc = r"Cluster"]
#[doc = "Cluster OUT_INT, containing OUT_INT_RAW, OUT_INT_ST, OUT_INT_ENA, OUT_INT_CLR"]
pub mod out_int;
#[doc = "Configure 0 register of Tx channel0\n\nRead-write, reset value `0x08`. Fields: [`R`](out_conf0::R), [`W`](out_conf0::W)."]
pub type OUT_CONF0 = crate::Reg<out_conf0::OUT_CONF0_SPEC>;
#[doc = "Configure 0 register of Tx channel0"]
pub mod out_conf0;
#[doc = "Configure 1 register of Tx channel0\n\nRead-write, reset value `0`. Fields: [`R`](out_conf1::R), [`W`](out_conf1::W)."]
pub type OUT_CONF1 = crate::Reg<out_conf1::OUT_CONF1_SPEC>;
#[doc = "Configure 1 register of Tx channel0"]
pub mod out_conf1;
#[doc = "Transmit FIFO status of Tx channel0\n\nRead-only, reset value `0x7f80_8802`. Fields: [`R`](outfifo_status::R)."]
pub type OUTFIFO_STATUS = crate::Reg<outfifo_status::OUTFIFO_STATUS_SPEC>;
#[doc = "Transmit FIFO status of Tx channel0"]
pub mod outfifo_status;
#[doc = "Push control register of Tx channel0\n\nRead-write, reset value `0`. Fields: [`R`](out_push::R), [`W`](out_push::W)."]
pub type OUT_PUSH = crate::Reg<out_push::OUT_PUSH_SPEC>;
#[doc = "Push control register of Tx channel0"]
pub mod out_push;
#[doc = "Link descriptor configure and control register of Tx channel0\n\nRead-write, reset value `0x08`. Fields: [`R`](out_link1::R), [`W`](out_link1::W)."]
pub type OUT_LINK1 = crate::Reg<out_link1::OUT_LINK1_SPEC>;
#[doc = "Link descriptor configure and control register of Tx channel0"]
pub mod out_link1;
#[doc = "Link descriptor configure and control register of Tx channel0\n\nRead-write, reset value `0`. Fields: [`R`](out_link2::R), [`W`](out_link2::W)."]
pub type OUT_LINK2 = crate::Reg<out_link2::OUT_LINK2_SPEC>;
#[doc = "Link descriptor configure and control register of Tx channel0"]
pub mod out_link2;
#[doc = "Transmit status of Tx channel0\n\nRead-only, reset value `0`. Fields: [`R`](out_state::R)."]
pub type OUT_STATE = crate::Reg<out_state::OUT_STATE_SPEC>;
#[doc = "Transmit status of Tx channel0"]
pub mod out_state;
#[doc = "Outlink descriptor address when EOF occurs of Tx channel0\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_des_addr::R)."]
pub type OUT_EOF_DES_ADDR = crate::Reg<out_eof_des_addr::OUT_EOF_DES_ADDR_SPEC>;
#[doc = "Outlink descriptor address when EOF occurs of Tx channel0"]
pub mod out_eof_des_addr;
#[doc = "The last outlink descriptor address when EOF occurs of Tx channel0\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_bfr_des_addr::R)."]
pub type OUT_EOF_BFR_DES_ADDR = crate::Reg<out_eof_bfr_des_addr::OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = "The last outlink descriptor address when EOF occurs of Tx channel0"]
pub mod out_eof_bfr_des_addr;
#[doc = "Current outlink descriptor address of Tx channel0\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr::R)."]
pub type OUT_DSCR = crate::Reg<out_dscr::OUT_DSCR_SPEC>;
#[doc = "Current outlink descriptor address of Tx channel0"]
pub mod out_dscr;
#[doc = "The last outlink descriptor address of Tx channel0\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_bf0::R)."]
pub type OUT_DSCR_BF0 = crate::Reg<out_dscr_bf0::OUT_DSCR_BF0_SPEC>;
#[doc = "The last outlink descriptor address of Tx channel0"]
pub mod out_dscr_bf0;
#[doc = "The second-to-last outlink descriptor address of Tx channel0\n\nRead-only, reset value `0`. Fields: [`R`](out_dscr_bf1::R)."]
pub type OUT_DSCR_BF1 = crate::Reg<out_dscr_bf1::OUT_DSCR_BF1_SPEC>;
#[doc = "The second-to-last outlink descriptor address of Tx channel0"]
pub mod out_dscr_bf1;
#[doc = "Priority register of Tx channel0.\n\nRead-write, reset value `0`. Fields: [`R`](out_pri::R), [`W`](out_pri::W)."]
pub type OUT_PRI = crate::Reg<out_pri::OUT_PRI_SPEC>;
#[doc = "Priority register of Tx channel0."]
pub mod out_pri;
#[doc = "Peripheral selection of Tx channel0\n\nRead-write, reset value `0x3f`. Fields: [`R`](out_peri_sel::R), [`W`](out_peri_sel::W)."]
pub type OUT_PERI_SEL = crate::Reg<out_peri_sel::OUT_PERI_SEL_SPEC>;
#[doc = "Peripheral selection of Tx channel0"]
pub mod out_peri_sel;
#[doc = "Cluster CRC, containing OUT_CRC_INIT_DATA, TX_CRC_WIDTH, OUT_CRC_CLEAR, OUT_CRC_FINAL_RESULT, TX_CRC_EN_WR_DATA, TX_CRC_EN_ADDR, TX_CRC_DATA_EN_WR_DATA, TX_CRC_DATA_EN_ADDR"]
pub use self::crc::CRC;
#[doc = r"Cluster"]
#[doc = "Cluster CRC, containing OUT_CRC_INIT_DATA, TX_CRC_WIDTH, OUT_CRC_CLEAR, OUT_CRC_FINAL_RESULT, TX_CRC_EN_WR_DATA, TX_CRC_EN_ADDR, TX_CRC_DATA_EN_WR_DATA, TX_CRC_DATA_EN_ADDR"]
pub mod crc;
