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
    pub const fn rd_status(self) -> RD_STATUS {
        unsafe { <RD_STATUS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn clock(self) -> CLOCK {
        unsafe { <CLOCK>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn user(self) -> USER {
        unsafe { <USER>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn user1(self) -> USER1 {
        unsafe { <USER1>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn user2(self) -> USER2 {
        unsafe { <USER2>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn mosi_dlen(self) -> MOSI_DLEN {
        unsafe { <MOSI_DLEN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn miso_dlen(self) -> MISO_DLEN {
        unsafe { <MISO_DLEN>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn slv_wr_status(self) -> SLV_WR_STATUS {
        unsafe { <SLV_WR_STATUS>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn pin(self) -> PIN {
        unsafe { <PIN>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn slave(self) -> SLAVE {
        unsafe { <SLAVE>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn slave1(self) -> SLAVE1 {
        unsafe { <SLAVE1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn slave2(self) -> SLAVE2 {
        unsafe { <SLAVE2>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn slave3(self) -> SLAVE3 {
        unsafe { <SLAVE3>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn slv_wrbuf_dlen(self) -> SLV_WRBUF_DLEN {
        unsafe { <SLV_WRBUF_DLEN>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn slv_rdbuf_dlen(self) -> SLV_RDBUF_DLEN {
        unsafe { <SLV_RDBUF_DLEN>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn cache_fctrl(self) -> CACHE_FCTRL {
        unsafe { <CACHE_FCTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn cache_sctrl(self) -> CACHE_SCTRL {
        unsafe { <CACHE_SCTRL>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn sram_cmd(self) -> SRAM_CMD {
        unsafe { <SRAM_CMD>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn sram_drd_cmd(self) -> SRAM_DRD_CMD {
        unsafe { <SRAM_DRD_CMD>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn sram_dwr_cmd(self) -> SRAM_DWR_CMD {
        unsafe { <SRAM_DWR_CMD>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn slv_rd_bit(self) -> SLV_RD_BIT {
        unsafe { <SLV_RD_BIT>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x80..0xc0 - "]
    #[inline(always)]
    pub const fn w(self, n: usize) -> W {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <W>::from_ptr(self.ptr.wrapping_add(128 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x80..0xc0 - "]
    #[inline(always)]
    pub fn w_iter(self) -> crate::ArrayIter<W> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(128), 4, 16) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn tx_crc(self) -> TX_CRC {
        unsafe { <TX_CRC>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xf0 - "]
    #[inline(always)]
    pub const fn ext0(self) -> EXT0 {
        unsafe { <EXT0>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - "]
    #[inline(always)]
    pub const fn ext1(self) -> EXT1 {
        unsafe { <EXT1>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - "]
    #[inline(always)]
    pub const fn ext2(self) -> EXT2 {
        unsafe { <EXT2>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - "]
    #[inline(always)]
    pub const fn ext3(self) -> EXT3 {
        unsafe { <EXT3>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - "]
    #[inline(always)]
    pub const fn dma_conf(self) -> DMA_CONF {
        unsafe { <DMA_CONF>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - "]
    #[inline(always)]
    pub const fn dma_out_link(self) -> DMA_OUT_LINK {
        unsafe { <DMA_OUT_LINK>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - "]
    #[inline(always)]
    pub const fn dma_in_link(self) -> DMA_IN_LINK {
        unsafe { <DMA_IN_LINK>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - "]
    #[inline(always)]
    pub const fn dma_status(self) -> DMA_STATUS {
        unsafe { <DMA_STATUS>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - "]
    #[inline(always)]
    pub const fn dma_int_ena(self) -> DMA_INT_ENA {
        unsafe { <DMA_INT_ENA>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - "]
    #[inline(always)]
    pub const fn dma_int_raw(self) -> DMA_INT_RAW {
        unsafe { <DMA_INT_RAW>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - "]
    #[inline(always)]
    pub const fn dma_int_st(self) -> DMA_INT_ST {
        unsafe { <DMA_INT_ST>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - "]
    #[inline(always)]
    pub const fn dma_int_clr(self) -> DMA_INT_CLR {
        unsafe { <DMA_INT_CLR>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - "]
    #[inline(always)]
    pub const fn in_err_eof_des_addr(self) -> IN_ERR_EOF_DES_ADDR {
        unsafe { <IN_ERR_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - "]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr(self) -> IN_SUC_EOF_DES_ADDR {
        unsafe { <IN_SUC_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - "]
    #[inline(always)]
    pub const fn inlink_dscr(self) -> INLINK_DSCR {
        unsafe { <INLINK_DSCR>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - "]
    #[inline(always)]
    pub const fn inlink_dscr_bf0(self) -> INLINK_DSCR_BF0 {
        unsafe { <INLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - "]
    #[inline(always)]
    pub const fn inlink_dscr_bf1(self) -> INLINK_DSCR_BF1 {
        unsafe { <INLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - "]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr(self) -> OUT_EOF_BFR_DES_ADDR {
        unsafe { <OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - "]
    #[inline(always)]
    pub const fn out_eof_des_addr(self) -> OUT_EOF_DES_ADDR {
        unsafe { <OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - "]
    #[inline(always)]
    pub const fn outlink_dscr(self) -> OUTLINK_DSCR {
        unsafe { <OUTLINK_DSCR>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - "]
    #[inline(always)]
    pub const fn outlink_dscr_bf0(self) -> OUTLINK_DSCR_BF0 {
        unsafe { <OUTLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - "]
    #[inline(always)]
    pub const fn outlink_dscr_bf1(self) -> OUTLINK_DSCR_BF1 {
        unsafe { <OUTLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - "]
    #[inline(always)]
    pub const fn dma_rstatus(self) -> DMA_RSTATUS {
        unsafe { <DMA_RSTATUS>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - "]
    #[inline(always)]
    pub const fn dma_tstatus(self) -> DMA_TSTATUS {
        unsafe { <DMA_TSTATUS>::from_ptr(self.ptr.wrapping_add(332).cast()) }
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
#[doc = "Read-write, reset value `0x0020_a400`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = ""]
pub mod ctrl;
#[doc = "Read-write, reset value `0x5fff_0000`. Fields: [`R`](ctrl1::R), [`W`](ctrl1::W)."]
pub type CTRL1 = crate::Reg<ctrl1::CTRL1_SPEC>;
#[doc = ""]
pub mod ctrl1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rd_status::R), [`W`](rd_status::W)."]
pub type RD_STATUS = crate::Reg<rd_status::RD_STATUS_SPEC>;
#[doc = ""]
pub mod rd_status;
#[doc = "Read-write, reset value `0x11`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = ""]
pub mod ctrl2;
#[doc = "Read-write, reset value `0x8000_3043`. Fields: [`R`](clock::R), [`W`](clock::W)."]
pub type CLOCK = crate::Reg<clock::CLOCK_SPEC>;
#[doc = ""]
pub mod clock;
#[doc = "Read-write, reset value `0x8000_0040`. Fields: [`R`](user::R), [`W`](user::W)."]
pub type USER = crate::Reg<user::USER_SPEC>;
#[doc = ""]
pub mod user;
#[doc = "Read-write, reset value `0x5c00_0007`. Fields: [`R`](user1::R), [`W`](user1::W)."]
pub type USER1 = crate::Reg<user1::USER1_SPEC>;
#[doc = ""]
pub mod user1;
#[doc = "Read-write, reset value `0x7000_0000`. Fields: [`R`](user2::R), [`W`](user2::W)."]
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
#[doc = "Read-write, reset value `0`. Fields: [`R`](slv_wr_status::R), [`W`](slv_wr_status::W)."]
pub type SLV_WR_STATUS = crate::Reg<slv_wr_status::SLV_WR_STATUS_SPEC>;
#[doc = ""]
pub mod slv_wr_status;
#[doc = "Read-write, reset value `0x06`. Fields: [`R`](pin::R), [`W`](pin::W)."]
pub type PIN = crate::Reg<pin::PIN_SPEC>;
#[doc = ""]
pub mod pin;
#[doc = "Read-write, reset value `0x20`. Fields: [`R`](slave::R), [`W`](slave::W)."]
pub type SLAVE = crate::Reg<slave::SLAVE_SPEC>;
#[doc = ""]
pub mod slave;
#[doc = "Read-write, reset value `0x0200_0000`. Fields: [`R`](slave1::R), [`W`](slave1::W)."]
pub type SLAVE1 = crate::Reg<slave1::SLAVE1_SPEC>;
#[doc = ""]
pub mod slave1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slave2::R), [`W`](slave2::W)."]
pub type SLAVE2 = crate::Reg<slave2::SLAVE2_SPEC>;
#[doc = ""]
pub mod slave2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slave3::R), [`W`](slave3::W)."]
pub type SLAVE3 = crate::Reg<slave3::SLAVE3_SPEC>;
#[doc = ""]
pub mod slave3;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slv_wrbuf_dlen::R), [`W`](slv_wrbuf_dlen::W)."]
pub type SLV_WRBUF_DLEN = crate::Reg<slv_wrbuf_dlen::SLV_WRBUF_DLEN_SPEC>;
#[doc = ""]
pub mod slv_wrbuf_dlen;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slv_rdbuf_dlen::R), [`W`](slv_rdbuf_dlen::W)."]
pub type SLV_RDBUF_DLEN = crate::Reg<slv_rdbuf_dlen::SLV_RDBUF_DLEN_SPEC>;
#[doc = ""]
pub mod slv_rdbuf_dlen;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cache_fctrl::R), [`W`](cache_fctrl::W)."]
pub type CACHE_FCTRL = crate::Reg<cache_fctrl::CACHE_FCTRL_SPEC>;
#[doc = ""]
pub mod cache_fctrl;
#[doc = "Read-write, reset value `0x15c0_4830`. Fields: [`R`](cache_sctrl::R), [`W`](cache_sctrl::W)."]
pub type CACHE_SCTRL = crate::Reg<cache_sctrl::CACHE_SCTRL_SPEC>;
#[doc = ""]
pub mod cache_sctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sram_cmd::R), [`W`](sram_cmd::W)."]
pub type SRAM_CMD = crate::Reg<sram_cmd::SRAM_CMD_SPEC>;
#[doc = ""]
pub mod sram_cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sram_drd_cmd::R), [`W`](sram_drd_cmd::W)."]
pub type SRAM_DRD_CMD = crate::Reg<sram_drd_cmd::SRAM_DRD_CMD_SPEC>;
#[doc = ""]
pub mod sram_drd_cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sram_dwr_cmd::R), [`W`](sram_dwr_cmd::W)."]
pub type SRAM_DWR_CMD = crate::Reg<sram_dwr_cmd::SRAM_DWR_CMD_SPEC>;
#[doc = ""]
pub mod sram_dwr_cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](slv_rd_bit::R), [`W`](slv_rd_bit::W)."]
pub type SLV_RD_BIT = crate::Reg<slv_rd_bit::SLV_RD_BIT_SPEC>;
#[doc = ""]
pub mod slv_rd_bit;
#[doc = "Read-write, reset value `0`. Fields: [`R`](w::R), [`W`](w::W)."]
pub type W = crate::Reg<w::W_SPEC>;
#[doc = ""]
pub mod w;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tx_crc::R), [`W`](tx_crc::W)."]
pub type TX_CRC = crate::Reg<tx_crc::TX_CRC_SPEC>;
#[doc = ""]
pub mod tx_crc;
#[doc = "Read-write, reset value `0x800a_0050`. Fields: [`R`](ext0::R), [`W`](ext0::W)."]
pub type EXT0 = crate::Reg<ext0::EXT0_SPEC>;
#[doc = ""]
pub mod ext0;
#[doc = "Read-write, reset value `0x800f_0000`. Fields: [`R`](ext1::R), [`W`](ext1::W)."]
pub type EXT1 = crate::Reg<ext1::EXT1_SPEC>;
#[doc = ""]
pub mod ext1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](ext2::R)."]
pub type EXT2 = crate::Reg<ext2::EXT2_SPEC>;
#[doc = ""]
pub mod ext2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ext3::R), [`W`](ext3::W)."]
pub type EXT3 = crate::Reg<ext3::EXT3_SPEC>;
#[doc = ""]
pub mod ext3;
#[doc = "Read-write, reset value `0x0200`. Fields: [`R`](dma_conf::R), [`W`](dma_conf::W)."]
pub type DMA_CONF = crate::Reg<dma_conf::DMA_CONF_SPEC>;
#[doc = ""]
pub mod dma_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dma_out_link::R), [`W`](dma_out_link::W)."]
pub type DMA_OUT_LINK = crate::Reg<dma_out_link::DMA_OUT_LINK_SPEC>;
#[doc = ""]
pub mod dma_out_link;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dma_in_link::R), [`W`](dma_in_link::W)."]
pub type DMA_IN_LINK = crate::Reg<dma_in_link::DMA_IN_LINK_SPEC>;
#[doc = ""]
pub mod dma_in_link;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_status::R)."]
pub type DMA_STATUS = crate::Reg<dma_status::DMA_STATUS_SPEC>;
#[doc = ""]
pub mod dma_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dma_int_ena::R), [`W`](dma_int_ena::W)."]
pub type DMA_INT_ENA = crate::Reg<dma_int_ena::DMA_INT_ENA_SPEC>;
#[doc = ""]
pub mod dma_int_ena;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_int_raw::R)."]
pub type DMA_INT_RAW = crate::Reg<dma_int_raw::DMA_INT_RAW_SPEC>;
#[doc = ""]
pub mod dma_int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_int_st::R)."]
pub type DMA_INT_ST = crate::Reg<dma_int_st::DMA_INT_ST_SPEC>;
#[doc = ""]
pub mod dma_int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dma_int_clr::R), [`W`](dma_int_clr::W)."]
pub type DMA_INT_CLR = crate::Reg<dma_int_clr::DMA_INT_CLR_SPEC>;
#[doc = ""]
pub mod dma_int_clr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](in_err_eof_des_addr::R)."]
pub type IN_ERR_EOF_DES_ADDR = crate::Reg<in_err_eof_des_addr::IN_ERR_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod in_err_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](in_suc_eof_des_addr::R)."]
pub type IN_SUC_EOF_DES_ADDR = crate::Reg<in_suc_eof_des_addr::IN_SUC_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod in_suc_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](inlink_dscr::R)."]
pub type INLINK_DSCR = crate::Reg<inlink_dscr::INLINK_DSCR_SPEC>;
#[doc = ""]
pub mod inlink_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](inlink_dscr_bf0::R)."]
pub type INLINK_DSCR_BF0 = crate::Reg<inlink_dscr_bf0::INLINK_DSCR_BF0_SPEC>;
#[doc = ""]
pub mod inlink_dscr_bf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](inlink_dscr_bf1::R)."]
pub type INLINK_DSCR_BF1 = crate::Reg<inlink_dscr_bf1::INLINK_DSCR_BF1_SPEC>;
#[doc = ""]
pub mod inlink_dscr_bf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](out_eof_bfr_des_addr::R)."]
pub type OUT_EOF_BFR_DES_ADDR = crate::Reg<out_eof_bfr_des_addr::OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = ""]
pub mod out_eof_bfr_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](out_eof_des_addr::R)."]
pub type OUT_EOF_DES_ADDR = crate::Reg<out_eof_des_addr::OUT_EOF_DES_ADDR_SPEC>;
#[doc = ""]
pub mod out_eof_des_addr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](outlink_dscr::R)."]
pub type OUTLINK_DSCR = crate::Reg<outlink_dscr::OUTLINK_DSCR_SPEC>;
#[doc = ""]
pub mod outlink_dscr;
#[doc = "Read-only, reset value `0`. Fields: [`R`](outlink_dscr_bf0::R)."]
pub type OUTLINK_DSCR_BF0 = crate::Reg<outlink_dscr_bf0::OUTLINK_DSCR_BF0_SPEC>;
#[doc = ""]
pub mod outlink_dscr_bf0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](outlink_dscr_bf1::R)."]
pub type OUTLINK_DSCR_BF1 = crate::Reg<outlink_dscr_bf1::OUTLINK_DSCR_BF1_SPEC>;
#[doc = ""]
pub mod outlink_dscr_bf1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_rstatus::R)."]
pub type DMA_RSTATUS = crate::Reg<dma_rstatus::DMA_RSTATUS_SPEC>;
#[doc = ""]
pub mod dma_rstatus;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dma_tstatus::R)."]
pub type DMA_TSTATUS = crate::Reg<dma_tstatus::DMA_TSTATUS_SPEC>;
#[doc = ""]
pub mod dma_tstatus;
pub use crate::apb_ctrl::{date, DATE};
