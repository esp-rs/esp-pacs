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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn addr(self) -> ADDR {
        unsafe { <ADDR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn ctrl1(self) -> CTRL1 {
        unsafe { <CTRL1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn clock(self) -> CLOCK {
        unsafe { <CLOCK>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn user(self) -> USER {
        unsafe { <USER>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn user1(self) -> USER1 {
        unsafe { <USER1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn user2(self) -> USER2 {
        unsafe { <USER2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn mosi_dlen(self) -> MOSI_DLEN {
        unsafe { <MOSI_DLEN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn miso_dlen(self) -> MISO_DLEN {
        unsafe { <MISO_DLEN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn rd_status(self) -> RD_STATUS {
        unsafe { <RD_STATUS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn misc(self) -> MISC {
        unsafe { <MISC>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn tx_crc(self) -> TX_CRC {
        unsafe { <TX_CRC>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn cache_fctrl(self) -> CACHE_FCTRL {
        unsafe { <CACHE_FCTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x58..0x98 - "]
    #[inline(always)]
    pub const fn w(self, n: usize) -> W {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <W>::from_ptr(self.ptr.wrapping_add(88 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x98 - "]
    #[inline(always)]
    pub fn w_iter(self) -> crate::ArrayIter<W> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 4, 16) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn flash_waiti_ctrl(self) -> FLASH_WAITI_CTRL {
        unsafe { <FLASH_WAITI_CTRL>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn flash_sus_ctrl(self) -> FLASH_SUS_CTRL {
        unsafe { <FLASH_SUS_CTRL>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn flash_sus_cmd(self) -> FLASH_SUS_CMD {
        unsafe { <FLASH_SUS_CMD>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn sus_status(self) -> SUS_STATUS {
        unsafe { <SUS_STATUS>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd4 - "]
    #[inline(always)]
    pub const fn ddr(self) -> DDR {
        unsafe { <DDR>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0x180 - "]
    #[inline(always)]
    pub const fn timing_cali(self) -> TIMING_CALI {
        unsafe { <TIMING_CALI>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x200 - "]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x3fc - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = ""]
pub mod cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](addr::R), [`W`](addr::W)."]
pub type ADDR = crate::Reg<addr::ADDR_SPEC>;
#[doc = ""]
pub mod addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = ""]
pub mod ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ctrl1::R), [`W`](ctrl1::W)."]
pub type CTRL1 = crate::Reg<ctrl1::CTRL1_SPEC>;
#[doc = ""]
pub mod ctrl1;
#[doc = "Write-only, reset value `0`. Fields: [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = ""]
pub mod ctrl2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clock::R), [`W`](clock::W)."]
pub type CLOCK = crate::Reg<clock::CLOCK_SPEC>;
#[doc = ""]
pub mod clock;
#[doc = "Read-write, reset value `0`. Fields: [`R`](user::R), [`W`](user::W)."]
pub type USER = crate::Reg<user::USER_SPEC>;
#[doc = ""]
pub mod user;
#[doc = "Read-write, reset value `0`. Fields: [`R`](user1::R), [`W`](user1::W)."]
pub type USER1 = crate::Reg<user1::USER1_SPEC>;
#[doc = ""]
pub mod user1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](user2::R), [`W`](user2::W)."]
pub type USER2 = crate::Reg<user2::USER2_SPEC>;
#[doc = ""]
pub mod user2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mosi_dlen::R), [`W`](mosi_dlen::W)."]
pub type MOSI_DLEN = crate::Reg<mosi_dlen::MOSI_DLEN_SPEC>;
#[doc = ""]
pub mod mosi_dlen;
#[doc = "Read-write, reset value `0`. Fields: [`R`](miso_dlen::R), [`W`](miso_dlen::W)."]
pub type MISO_DLEN = crate::Reg<miso_dlen::MISO_DLEN_SPEC>;
#[doc = ""]
pub mod miso_dlen;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rd_status::R), [`W`](rd_status::W)."]
pub type RD_STATUS = crate::Reg<rd_status::RD_STATUS_SPEC>;
#[doc = ""]
pub mod rd_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](misc::R), [`W`](misc::W)."]
pub type MISC = crate::Reg<misc::MISC_SPEC>;
#[doc = ""]
pub mod misc;
#[doc = "Read-only, reset value `0`. Fields: [`R`](tx_crc::R)."]
pub type TX_CRC = crate::Reg<tx_crc::TX_CRC_SPEC>;
#[doc = ""]
pub mod tx_crc;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cache_fctrl::R), [`W`](cache_fctrl::W)."]
pub type CACHE_FCTRL = crate::Reg<cache_fctrl::CACHE_FCTRL_SPEC>;
#[doc = ""]
pub mod cache_fctrl;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](w::R), [`W`](w::W)."]
pub type W = crate::Reg<w::W_SPEC>;
#[doc = ""]
pub mod w;
#[doc = "Read-write, reset value `0`. Fields: [`R`](flash_waiti_ctrl::R), [`W`](flash_waiti_ctrl::W)."]
pub type FLASH_WAITI_CTRL = crate::Reg<flash_waiti_ctrl::FLASH_WAITI_CTRL_SPEC>;
#[doc = ""]
pub mod flash_waiti_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](flash_sus_ctrl::R), [`W`](flash_sus_ctrl::W)."]
pub type FLASH_SUS_CTRL = crate::Reg<flash_sus_ctrl::FLASH_SUS_CTRL_SPEC>;
#[doc = ""]
pub mod flash_sus_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](flash_sus_cmd::R), [`W`](flash_sus_cmd::W)."]
pub type FLASH_SUS_CMD = crate::Reg<flash_sus_cmd::FLASH_SUS_CMD_SPEC>;
#[doc = ""]
pub mod flash_sus_cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sus_status::R), [`W`](sus_status::W)."]
pub type SUS_STATUS = crate::Reg<sus_status::SUS_STATUS_SPEC>;
#[doc = ""]
pub mod sus_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = ""]
pub mod int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = ""]
pub mod int_clr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = ""]
pub mod int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = ""]
pub mod int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ddr::R), [`W`](ddr::W)."]
pub type DDR = crate::Reg<ddr::DDR_SPEC>;
#[doc = ""]
pub mod ddr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](timing_cali::R), [`W`](timing_cali::W)."]
pub type TIMING_CALI = crate::Reg<timing_cali::TIMING_CALI_SPEC>;
#[doc = ""]
pub mod timing_cali;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = ""]
pub mod clock_gate;
#[doc = "Read-write, reset value `0`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = ""]
pub mod date;
