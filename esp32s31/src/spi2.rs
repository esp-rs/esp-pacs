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
    #[doc = "0x00 - Command control register"]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Address value register"]
    #[inline(always)]
    pub const fn addr(self) -> ADDR {
        unsafe { <ADDR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - SPI control register"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - SPI clock control register"]
    #[inline(always)]
    pub const fn clock(self) -> CLOCK {
        unsafe { <CLOCK>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - SPI USER control register"]
    #[inline(always)]
    pub const fn user(self) -> USER {
        unsafe { <USER>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - SPI USER control register 1"]
    #[inline(always)]
    pub const fn user1(self) -> USER1 {
        unsafe { <USER1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - SPI USER control register 2"]
    #[inline(always)]
    pub const fn user2(self) -> USER2 {
        unsafe { <USER2>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - SPI data bit length control register"]
    #[inline(always)]
    pub const fn ms_dlen(self) -> MS_DLEN {
        unsafe { <MS_DLEN>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - SPI misc register"]
    #[inline(always)]
    pub const fn misc(self) -> MISC {
        unsafe { <MISC>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - SPI input delay mode configuration"]
    #[inline(always)]
    pub const fn din_mode(self) -> DIN_MODE {
        unsafe { <DIN_MODE>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - SPI input delay number configuration"]
    #[inline(always)]
    pub const fn din_num(self) -> DIN_NUM {
        unsafe { <DIN_NUM>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - SPI output delay mode configuration"]
    #[inline(always)]
    pub const fn dout_mode(self) -> DOUT_MODE {
        unsafe { <DOUT_MODE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - SPI DMA control register"]
    #[inline(always)]
    pub const fn dma_conf(self) -> DMA_CONF {
        unsafe { <DMA_CONF>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - SPI interrupt enable register"]
    #[inline(always)]
    pub const fn dma_int_ena(self) -> DMA_INT_ENA {
        unsafe { <DMA_INT_ENA>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - SPI interrupt clear register"]
    #[inline(always)]
    pub const fn dma_int_clr(self) -> DMA_INT_CLR {
        unsafe { <DMA_INT_CLR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - SPI interrupt raw register"]
    #[inline(always)]
    pub const fn dma_int_raw(self) -> DMA_INT_RAW {
        unsafe { <DMA_INT_RAW>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - SPI interrupt status register"]
    #[inline(always)]
    pub const fn dma_int_st(self) -> DMA_INT_ST {
        unsafe { <DMA_INT_ST>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - SPI interrupt software set register"]
    #[inline(always)]
    pub const fn dma_int_set(self) -> DMA_INT_SET {
        unsafe { <DMA_INT_SET>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x98..0xd8 - SPI CPU-controlled buffer%s"]
    #[inline(always)]
    pub const fn w(self, n: usize) -> W {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <W>::from_ptr(self.ptr.wrapping_add(152 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x98..0xd8 - SPI CPU-controlled buffer%s"]
    #[inline(always)]
    pub fn w_iter(self) -> crate::ArrayIter<W> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(152), 4, 16) }
    }
    #[doc = "0xe0 - SPI slave control register"]
    #[inline(always)]
    pub const fn slave(self) -> SLAVE {
        unsafe { <SLAVE>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - SPI slave control register 1"]
    #[inline(always)]
    pub const fn slave1(self) -> SLAVE1 {
        unsafe { <SLAVE1>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - SPI module clock and register clock control"]
    #[inline(always)]
    pub const fn clk_gate(self) -> CLK_GATE {
        unsafe { <CLK_GATE>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xf0 - Version control"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
}
#[doc = "Command control register\n\nRead-write, reset value `0`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "Command control register"]
pub mod cmd;
#[doc = "Address value register\n\nRead-write, reset value `0`. Fields: [`R`](addr::R), [`W`](addr::W)."]
pub type ADDR = crate::Reg<addr::ADDR_SPEC>;
#[doc = "Address value register"]
pub mod addr;
#[doc = "SPI control register\n\nRead-write, reset value `0x003c_0000`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "SPI control register"]
pub mod ctrl;
#[doc = "SPI clock control register\n\nRead-write, reset value `0x8000_3043`. Fields: [`R`](clock::R), [`W`](clock::W)."]
pub type CLOCK = crate::Reg<clock::CLOCK_SPEC>;
#[doc = "SPI clock control register"]
pub mod clock;
#[doc = "SPI USER control register\n\nRead-write, reset value `0x8000_00c0`. Fields: [`R`](user::R), [`W`](user::W)."]
pub type USER = crate::Reg<user::USER_SPEC>;
#[doc = "SPI USER control register"]
pub mod user;
#[doc = "SPI USER control register 1\n\nRead-write, reset value `0xb841_0007`. Fields: [`R`](user1::R), [`W`](user1::W)."]
pub type USER1 = crate::Reg<user1::USER1_SPEC>;
#[doc = "SPI USER control register 1"]
pub mod user1;
#[doc = "SPI USER control register 2\n\nRead-write, reset value `0x7800_0000`. Fields: [`R`](user2::R), [`W`](user2::W)."]
pub type USER2 = crate::Reg<user2::USER2_SPEC>;
#[doc = "SPI USER control register 2"]
pub mod user2;
#[doc = "SPI data bit length control register\n\nRead-write, reset value `0`. Fields: [`R`](ms_dlen::R), [`W`](ms_dlen::W)."]
pub type MS_DLEN = crate::Reg<ms_dlen::MS_DLEN_SPEC>;
#[doc = "SPI data bit length control register"]
pub mod ms_dlen;
#[doc = "SPI misc register\n\nRead-write, reset value `0x3e`. Fields: [`R`](misc::R), [`W`](misc::W)."]
pub type MISC = crate::Reg<misc::MISC_SPEC>;
#[doc = "SPI misc register"]
pub mod misc;
#[doc = "SPI input delay mode configuration\n\nRead-write, reset value `0`. Fields: [`R`](din_mode::R), [`W`](din_mode::W)."]
pub type DIN_MODE = crate::Reg<din_mode::DIN_MODE_SPEC>;
#[doc = "SPI input delay mode configuration"]
pub mod din_mode;
#[doc = "SPI input delay number configuration\n\nRead-write, reset value `0`. Fields: [`R`](din_num::R), [`W`](din_num::W)."]
pub type DIN_NUM = crate::Reg<din_num::DIN_NUM_SPEC>;
#[doc = "SPI input delay number configuration"]
pub mod din_num;
#[doc = "SPI output delay mode configuration\n\nRead-write, reset value `0`. Fields: [`R`](dout_mode::R), [`W`](dout_mode::W)."]
pub type DOUT_MODE = crate::Reg<dout_mode::DOUT_MODE_SPEC>;
#[doc = "SPI output delay mode configuration"]
pub mod dout_mode;
#[doc = "SPI DMA control register\n\nRead-write, reset value `0x03`. Fields: [`R`](dma_conf::R), [`W`](dma_conf::W)."]
pub type DMA_CONF = crate::Reg<dma_conf::DMA_CONF_SPEC>;
#[doc = "SPI DMA control register"]
pub mod dma_conf;
#[doc = "SPI interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](dma_int_ena::R), [`W`](dma_int_ena::W)."]
pub type DMA_INT_ENA = crate::Reg<dma_int_ena::DMA_INT_ENA_SPEC>;
#[doc = "SPI interrupt enable register"]
pub mod dma_int_ena;
#[doc = "SPI interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](dma_int_clr::W)."]
pub type DMA_INT_CLR = crate::Reg<dma_int_clr::DMA_INT_CLR_SPEC>;
#[doc = "SPI interrupt clear register"]
pub mod dma_int_clr;
#[doc = "SPI interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](dma_int_raw::R), [`W`](dma_int_raw::W)."]
pub type DMA_INT_RAW = crate::Reg<dma_int_raw::DMA_INT_RAW_SPEC>;
#[doc = "SPI interrupt raw register"]
pub mod dma_int_raw;
#[doc = "SPI interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](dma_int_st::R)."]
pub type DMA_INT_ST = crate::Reg<dma_int_st::DMA_INT_ST_SPEC>;
#[doc = "SPI interrupt status register"]
pub mod dma_int_st;
#[doc = "SPI interrupt software set register\n\nWrite-only, reset value `0`. Fields: [`W`](dma_int_set::W)."]
pub type DMA_INT_SET = crate::Reg<dma_int_set::DMA_INT_SET_SPEC>;
#[doc = "SPI interrupt software set register"]
pub mod dma_int_set;
#[doc = "SPI CPU-controlled buffer%s\n\nRead-write, reset value `0`. Fields: [`R`](w::R), [`W`](w::W)."]
pub type W = crate::Reg<w::W_SPEC>;
#[doc = "SPI CPU-controlled buffer%s"]
pub mod w;
#[doc = "SPI slave control register\n\nRead-write, reset value `0x0280_0000`. Fields: [`R`](slave::R), [`W`](slave::W)."]
pub type SLAVE = crate::Reg<slave::SLAVE_SPEC>;
#[doc = "SPI slave control register"]
pub mod slave;
#[doc = "SPI slave control register 1\n\nRead-write, reset value `0`. Fields: [`R`](slave1::R), [`W`](slave1::W)."]
pub type SLAVE1 = crate::Reg<slave1::SLAVE1_SPEC>;
#[doc = "SPI slave control register 1"]
pub mod slave1;
#[doc = "SPI module clock and register clock control\n\nRead-write, reset value `0`. Fields: [`R`](clk_gate::R), [`W`](clk_gate::W)."]
pub type CLK_GATE = crate::Reg<clk_gate::CLK_GATE_SPEC>;
#[doc = "SPI module clock and register clock control"]
pub mod clk_gate;
#[doc = "Version control\n\nRead-write, reset value `0x0240_3190`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control"]
pub mod date;
