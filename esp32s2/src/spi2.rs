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
    #[doc = "0x04 - Address value"]
    #[inline(always)]
    pub const fn addr(self) -> ADDR {
        unsafe { <ADDR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - SPI control register"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - SPI control register 1"]
    #[inline(always)]
    pub const fn ctrl1(self) -> CTRL1 {
        unsafe { <CTRL1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - SPI control register 2"]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - SPI clock control register"]
    #[inline(always)]
    pub const fn clock(self) -> CLOCK {
        unsafe { <CLOCK>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - SPI USER control register"]
    #[inline(always)]
    pub const fn user(self) -> USER {
        unsafe { <USER>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - SPI USER control register 1"]
    #[inline(always)]
    pub const fn user1(self) -> USER1 {
        unsafe { <USER1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - SPI USER control register 2"]
    #[inline(always)]
    pub const fn user2(self) -> USER2 {
        unsafe { <USER2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - MOSI length"]
    #[inline(always)]
    pub const fn mosi_dlen(self) -> MOSI_DLEN {
        unsafe { <MOSI_DLEN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - MISO length"]
    #[inline(always)]
    pub const fn miso_dlen(self) -> MISO_DLEN {
        unsafe { <MISO_DLEN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - SPI misc register"]
    #[inline(always)]
    pub const fn misc(self) -> MISC {
        unsafe { <MISC>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - SPI slave control register"]
    #[inline(always)]
    pub const fn slave(self) -> SLAVE {
        unsafe { <SLAVE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - SPI slave control register 1"]
    #[inline(always)]
    pub const fn slave1(self) -> SLAVE1 {
        unsafe { <SLAVE1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - SPI slave Wr_BUF interrupt and CONF control register"]
    #[inline(always)]
    pub const fn slv_wrbuf_dlen(self) -> SLV_WRBUF_DLEN {
        unsafe { <SLV_WRBUF_DLEN>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - SPI magic error and slave control register"]
    #[inline(always)]
    pub const fn slv_rdbuf_dlen(self) -> SLV_RDBUF_DLEN {
        unsafe { <SLV_RDBUF_DLEN>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - SPI interrupt control register"]
    #[inline(always)]
    pub const fn slv_rd_byte(self) -> SLV_RD_BYTE {
        unsafe { <SLV_RD_BYTE>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x40 - SPI Memory Cache SCTRL Register"]
    #[inline(always)]
    pub const fn cache_sctrl(self) -> CACHE_SCTRL {
        unsafe { <CACHE_SCTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - SPI master status and DMA read byte control register"]
    #[inline(always)]
    pub const fn fsm(self) -> FSM {
        unsafe { <FSM>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - SPI hold register"]
    #[inline(always)]
    pub const fn hold(self) -> HOLD {
        unsafe { <HOLD>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x48 - SPI Memory SRAM DRD CMD Register"]
    #[inline(always)]
    pub const fn sram_drd_cmd(self) -> SRAM_DRD_CMD {
        unsafe { <SRAM_DRD_CMD>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - SPI DMA control register"]
    #[inline(always)]
    pub const fn dma_conf(self) -> DMA_CONF {
        unsafe { <DMA_CONF>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x4c - SPI Memory SRAM DWR CMD Register"]
    #[inline(always)]
    pub const fn sram_dwr_cmd(self) -> SRAM_DWR_CMD {
        unsafe { <SRAM_DWR_CMD>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - SPI DMA TX link configuration"]
    #[inline(always)]
    pub const fn dma_out_link(self) -> DMA_OUT_LINK {
        unsafe { <DMA_OUT_LINK>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x50 - SPI Memory SRAM Clock Register"]
    #[inline(always)]
    pub const fn sram_clk(self) -> SRAM_CLK {
        unsafe { <SRAM_CLK>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - SPI DMA RX link configuration"]
    #[inline(always)]
    pub const fn dma_in_link(self) -> DMA_IN_LINK {
        unsafe { <DMA_IN_LINK>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - SPI DMA interrupt enable register"]
    #[inline(always)]
    pub const fn dma_int_ena(self) -> DMA_INT_ENA {
        unsafe { <DMA_INT_ENA>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - SPI DMA interrupt raw register"]
    #[inline(always)]
    pub const fn dma_int_raw(self) -> DMA_INT_RAW {
        unsafe { <DMA_INT_RAW>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - SPI DMA interrupt status register"]
    #[inline(always)]
    pub const fn dma_int_st(self) -> DMA_INT_ST {
        unsafe { <DMA_INT_ST>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - SPI DMA interrupt clear register"]
    #[inline(always)]
    pub const fn dma_int_clr(self) -> DMA_INT_CLR {
        unsafe { <DMA_INT_CLR>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - The latest SPI DMA RX descriptor address receiving error"]
    #[inline(always)]
    pub const fn in_err_eof_des_addr(self) -> IN_ERR_EOF_DES_ADDR {
        unsafe { <IN_ERR_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - The latest SPI DMA eof RX descriptor address"]
    #[inline(always)]
    pub const fn in_suc_eof_des_addr(self) -> IN_SUC_EOF_DES_ADDR {
        unsafe { <IN_SUC_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Current SPI DMA RX descriptor pointer"]
    #[inline(always)]
    pub const fn inlink_dscr(self) -> INLINK_DSCR {
        unsafe { <INLINK_DSCR>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Next SPI DMA RX descriptor pointer"]
    #[inline(always)]
    pub const fn inlink_dscr_bf0(self) -> INLINK_DSCR_BF0 {
        unsafe { <INLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Current SPI DMA RX buffer pointer"]
    #[inline(always)]
    pub const fn inlink_dscr_bf1(self) -> INLINK_DSCR_BF1 {
        unsafe { <INLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - The latest SPI DMA eof TX buffer address"]
    #[inline(always)]
    pub const fn out_eof_bfr_des_addr(self) -> OUT_EOF_BFR_DES_ADDR {
        unsafe { <OUT_EOF_BFR_DES_ADDR>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - The latest SPI DMA eof TX descriptor address"]
    #[inline(always)]
    pub const fn out_eof_des_addr(self) -> OUT_EOF_DES_ADDR {
        unsafe { <OUT_EOF_DES_ADDR>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Current SPI DMA TX descriptor pointer"]
    #[inline(always)]
    pub const fn outlink_dscr(self) -> OUTLINK_DSCR {
        unsafe { <OUTLINK_DSCR>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Next SPI DMA TX descriptor pointer"]
    #[inline(always)]
    pub const fn outlink_dscr_bf0(self) -> OUTLINK_DSCR_BF0 {
        unsafe { <OUTLINK_DSCR_BF0>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Current SPI DMA TX buffer pointer"]
    #[inline(always)]
    pub const fn outlink_dscr_bf1(self) -> OUTLINK_DSCR_BF1 {
        unsafe { <OUTLINK_DSCR_BF1>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - SPI DMA TX status"]
    #[inline(always)]
    pub const fn dma_outstatus(self) -> DMA_OUTSTATUS {
        unsafe { <DMA_OUTSTATUS>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - SPI DMA RX status"]
    #[inline(always)]
    pub const fn dma_instatus(self) -> DMA_INSTATUS {
        unsafe { <DMA_INSTATUS>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98..0xe0 - Data buffer %s"]
    #[inline(always)]
    pub const fn w(self, n: usize) -> W {
        #[allow(clippy::no_effect)]
        [(); 18][n];
        unsafe { <W>::from_ptr(self.ptr.wrapping_add(152 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x98..0xe0 - Data buffer %s"]
    #[inline(always)]
    pub fn w_iter(self) -> crate::ArrayIter<W> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(152), 4, 18) }
    }
    #[doc = "0xdc - SPI Memory Clock Gate Register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - SPI input delay mode configuration"]
    #[inline(always)]
    pub const fn din_mode(self) -> DIN_MODE {
        unsafe { <DIN_MODE>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - SPI input delay number configuration"]
    #[inline(always)]
    pub const fn din_num(self) -> DIN_NUM {
        unsafe { <DIN_NUM>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - SPI output delay mode configuration"]
    #[inline(always)]
    pub const fn dout_mode(self) -> DOUT_MODE {
        unsafe { <DOUT_MODE>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - SPI output delay number configuration"]
    #[inline(always)]
    pub const fn dout_num(self) -> DOUT_NUM {
        unsafe { <DOUT_NUM>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - LCD frame control register"]
    #[inline(always)]
    pub const fn lcd_ctrl(self) -> LCD_CTRL {
        unsafe { <LCD_CTRL>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - LCD frame control1 register"]
    #[inline(always)]
    pub const fn lcd_ctrl1(self) -> LCD_CTRL1 {
        unsafe { <LCD_CTRL1>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - LCD frame control2 register"]
    #[inline(always)]
    pub const fn lcd_ctrl2(self) -> LCD_CTRL2 {
        unsafe { <LCD_CTRL2>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - LCD delay number"]
    #[inline(always)]
    pub const fn lcd_d_mode(self) -> LCD_D_MODE {
        unsafe { <LCD_D_MODE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - LCD delay mode"]
    #[inline(always)]
    pub const fn lcd_d_num(self) -> LCD_D_NUM {
        unsafe { <LCD_D_NUM>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x3fc - SPI version control"]
    #[inline(always)]
    pub const fn reg_date(self) -> REG_DATE {
        unsafe { <REG_DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Command control register\n\nRead-write, reset value `0`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "Command control register"]
pub mod cmd;
#[doc = "Address value\n\nRead-write, reset value `0`. Fields: [`R`](addr::R), [`W`](addr::W)."]
pub type ADDR = crate::Reg<addr::ADDR_SPEC>;
#[doc = "Address value"]
pub mod addr;
#[doc = "SPI control register\n\nRead-write, reset value `0x002c_0000`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "SPI control register"]
pub mod ctrl;
#[doc = "SPI control register 1\n\nRead-write, reset value `0x4010`. Fields: [`R`](ctrl1::R), [`W`](ctrl1::W)."]
pub type CTRL1 = crate::Reg<ctrl1::CTRL1_SPEC>;
#[doc = "SPI control register 1"]
pub mod ctrl1;
#[doc = "SPI control register 2\n\nRead-write, reset value `0x2000`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = "SPI control register 2"]
pub mod ctrl2;
#[doc = "SPI clock control register\n\nRead-write, reset value `0x8000_3043`. Fields: [`R`](clock::R), [`W`](clock::W)."]
pub type CLOCK = crate::Reg<clock::CLOCK_SPEC>;
#[doc = "SPI clock control register"]
pub mod clock;
#[doc = "SPI USER control register\n\nRead-write, reset value `0x8000_00c0`. Fields: [`R`](user::R), [`W`](user::W)."]
pub type USER = crate::Reg<user::USER_SPEC>;
#[doc = "SPI USER control register"]
pub mod user;
#[doc = "SPI USER control register 1\n\nRead-write, reset value `0xb800_0007`. Fields: [`R`](user1::R), [`W`](user1::W)."]
pub type USER1 = crate::Reg<user1::USER1_SPEC>;
#[doc = "SPI USER control register 1"]
pub mod user1;
#[doc = "SPI USER control register 2\n\nRead-write, reset value `0x7000_0000`. Fields: [`R`](user2::R), [`W`](user2::W)."]
pub type USER2 = crate::Reg<user2::USER2_SPEC>;
#[doc = "SPI USER control register 2"]
pub mod user2;
#[doc = "MOSI length\n\nRead-write, reset value `0`. Fields: [`R`](mosi_dlen::R), [`W`](mosi_dlen::W)."]
pub type MOSI_DLEN = crate::Reg<mosi_dlen::MOSI_DLEN_SPEC>;
#[doc = "MOSI length"]
pub mod mosi_dlen;
#[doc = "MISO length\n\nRead-write, reset value `0`. Fields: [`R`](miso_dlen::R), [`W`](miso_dlen::W)."]
pub type MISO_DLEN = crate::Reg<miso_dlen::MISO_DLEN_SPEC>;
#[doc = "MISO length"]
pub mod miso_dlen;
#[doc = "SPI misc register\n\nRead-write, reset value `0x3e`. Fields: [`R`](misc::R), [`W`](misc::W)."]
pub type MISC = crate::Reg<misc::MISC_SPEC>;
#[doc = "SPI misc register"]
pub mod misc;
#[doc = "SPI slave control register\n\nRead-write, reset value `0x0200`. Fields: [`R`](slave::R), [`W`](slave::W)."]
pub type SLAVE = crate::Reg<slave::SLAVE_SPEC>;
#[doc = "SPI slave control register"]
pub mod slave;
#[doc = "SPI slave control register 1\n\nRead-write, reset value `0`. Fields: [`R`](slave1::R), [`W`](slave1::W)."]
pub type SLAVE1 = crate::Reg<slave1::SLAVE1_SPEC>;
#[doc = "SPI slave control register 1"]
pub mod slave1;
#[doc = "SPI slave Wr_BUF interrupt and CONF control register\n\nRead-write, reset value `0xd800_0000`. Fields: [`R`](slv_wrbuf_dlen::R), [`W`](slv_wrbuf_dlen::W)."]
pub type SLV_WRBUF_DLEN = crate::Reg<slv_wrbuf_dlen::SLV_WRBUF_DLEN_SPEC>;
#[doc = "SPI slave Wr_BUF interrupt and CONF control register"]
pub mod slv_wrbuf_dlen;
#[doc = "SPI magic error and slave control register\n\nRead-write, reset value `0`. Fields: [`R`](slv_rdbuf_dlen::R), [`W`](slv_rdbuf_dlen::W)."]
pub type SLV_RDBUF_DLEN = crate::Reg<slv_rdbuf_dlen::SLV_RDBUF_DLEN_SPEC>;
#[doc = "SPI magic error and slave control register"]
pub mod slv_rdbuf_dlen;
#[doc = "SPI interrupt control register\n\nRead-write, reset value `0x0a00_0000`. Fields: [`R`](slv_rd_byte::R), [`W`](slv_rd_byte::W)."]
pub type SLV_RD_BYTE = crate::Reg<slv_rd_byte::SLV_RD_BYTE_SPEC>;
#[doc = "SPI interrupt control register"]
pub mod slv_rd_byte;
#[doc = "SPI Memory Cache SCTRL Register\n\nRead-write, reset value `0`. Fields: [`R`](cache_sctrl::R), [`W`](cache_sctrl::W)."]
pub type CACHE_SCTRL = crate::Reg<cache_sctrl::CACHE_SCTRL_SPEC>;
#[doc = "SPI Memory Cache SCTRL Register"]
pub mod cache_sctrl;
#[doc = "SPI master status and DMA read byte control register\n\nRead-write, reset value `0`. Fields: [`R`](fsm::R), [`W`](fsm::W)."]
pub type FSM = crate::Reg<fsm::FSM_SPEC>;
#[doc = "SPI master status and DMA read byte control register"]
pub mod fsm;
#[doc = "SPI hold register\n\nRead-write, reset value `0`. Fields: [`R`](hold::R), [`W`](hold::W)."]
pub type HOLD = crate::Reg<hold::HOLD_SPEC>;
#[doc = "SPI hold register"]
pub mod hold;
#[doc = "SPI Memory SRAM DRD CMD Register\n\nRead-write, reset value `0`. Fields: [`R`](sram_drd_cmd::R), [`W`](sram_drd_cmd::W)."]
pub type SRAM_DRD_CMD = crate::Reg<sram_drd_cmd::SRAM_DRD_CMD_SPEC>;
#[doc = "SPI Memory SRAM DRD CMD Register"]
pub mod sram_drd_cmd;
#[doc = "SPI DMA control register\n\nRead-write, reset value `0x0200`. Fields: [`R`](dma_conf::R), [`W`](dma_conf::W)."]
pub type DMA_CONF = crate::Reg<dma_conf::DMA_CONF_SPEC>;
#[doc = "SPI DMA control register"]
pub mod dma_conf;
#[doc = "SPI Memory SRAM DWR CMD Register\n\nRead-write, reset value `0`. Fields: [`R`](sram_dwr_cmd::R), [`W`](sram_dwr_cmd::W)."]
pub type SRAM_DWR_CMD = crate::Reg<sram_dwr_cmd::SRAM_DWR_CMD_SPEC>;
#[doc = "SPI Memory SRAM DWR CMD Register"]
pub mod sram_dwr_cmd;
#[doc = "SPI DMA TX link configuration\n\nRead-write, reset value `0`. Fields: [`R`](dma_out_link::R), [`W`](dma_out_link::W)."]
pub type DMA_OUT_LINK = crate::Reg<dma_out_link::DMA_OUT_LINK_SPEC>;
#[doc = "SPI DMA TX link configuration"]
pub mod dma_out_link;
#[doc = "SPI Memory SRAM Clock Register\n\nRead-write, reset value `0`. Fields: [`R`](sram_clk::R), [`W`](sram_clk::W)."]
pub type SRAM_CLK = crate::Reg<sram_clk::SRAM_CLK_SPEC>;
#[doc = "SPI Memory SRAM Clock Register"]
pub mod sram_clk;
#[doc = "SPI DMA RX link configuration\n\nRead-write, reset value `0`. Fields: [`R`](dma_in_link::R), [`W`](dma_in_link::W)."]
pub type DMA_IN_LINK = crate::Reg<dma_in_link::DMA_IN_LINK_SPEC>;
#[doc = "SPI DMA RX link configuration"]
pub mod dma_in_link;
#[doc = "SPI DMA interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](dma_int_ena::R), [`W`](dma_int_ena::W)."]
pub type DMA_INT_ENA = crate::Reg<dma_int_ena::DMA_INT_ENA_SPEC>;
#[doc = "SPI DMA interrupt enable register"]
pub mod dma_int_ena;
#[doc = "SPI DMA interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](dma_int_raw::R), [`W`](dma_int_raw::W)."]
pub type DMA_INT_RAW = crate::Reg<dma_int_raw::DMA_INT_RAW_SPEC>;
#[doc = "SPI DMA interrupt raw register"]
pub mod dma_int_raw;
#[doc = "SPI DMA interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](dma_int_st::R), [`W`](dma_int_st::W)."]
pub type DMA_INT_ST = crate::Reg<dma_int_st::DMA_INT_ST_SPEC>;
#[doc = "SPI DMA interrupt status register"]
pub mod dma_int_st;
#[doc = "SPI DMA interrupt clear register\n\nRead-write, reset value `0`. Fields: [`R`](dma_int_clr::R), [`W`](dma_int_clr::W)."]
pub type DMA_INT_CLR = crate::Reg<dma_int_clr::DMA_INT_CLR_SPEC>;
#[doc = "SPI DMA interrupt clear register"]
pub mod dma_int_clr;
#[doc = "The latest SPI DMA RX descriptor address receiving error\n\nRead-only, reset value `0`. Fields: [`R`](in_err_eof_des_addr::R)."]
pub type IN_ERR_EOF_DES_ADDR = crate::Reg<in_err_eof_des_addr::IN_ERR_EOF_DES_ADDR_SPEC>;
#[doc = "The latest SPI DMA RX descriptor address receiving error"]
pub mod in_err_eof_des_addr;
#[doc = "The latest SPI DMA eof RX descriptor address\n\nRead-only, reset value `0`. Fields: [`R`](in_suc_eof_des_addr::R)."]
pub type IN_SUC_EOF_DES_ADDR = crate::Reg<in_suc_eof_des_addr::IN_SUC_EOF_DES_ADDR_SPEC>;
#[doc = "The latest SPI DMA eof RX descriptor address"]
pub mod in_suc_eof_des_addr;
#[doc = "Current SPI DMA RX descriptor pointer\n\nRead-only, reset value `0`. Fields: [`R`](inlink_dscr::R)."]
pub type INLINK_DSCR = crate::Reg<inlink_dscr::INLINK_DSCR_SPEC>;
#[doc = "Current SPI DMA RX descriptor pointer"]
pub mod inlink_dscr;
#[doc = "Next SPI DMA RX descriptor pointer\n\nRead-only, reset value `0`. Fields: [`R`](inlink_dscr_bf0::R)."]
pub type INLINK_DSCR_BF0 = crate::Reg<inlink_dscr_bf0::INLINK_DSCR_BF0_SPEC>;
#[doc = "Next SPI DMA RX descriptor pointer"]
pub mod inlink_dscr_bf0;
#[doc = "Current SPI DMA RX buffer pointer\n\nRead-only, reset value `0`. Fields: [`R`](inlink_dscr_bf1::R)."]
pub type INLINK_DSCR_BF1 = crate::Reg<inlink_dscr_bf1::INLINK_DSCR_BF1_SPEC>;
#[doc = "Current SPI DMA RX buffer pointer"]
pub mod inlink_dscr_bf1;
#[doc = "The latest SPI DMA eof TX buffer address\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_bfr_des_addr::R)."]
pub type OUT_EOF_BFR_DES_ADDR = crate::Reg<out_eof_bfr_des_addr::OUT_EOF_BFR_DES_ADDR_SPEC>;
#[doc = "The latest SPI DMA eof TX buffer address"]
pub mod out_eof_bfr_des_addr;
#[doc = "The latest SPI DMA eof TX descriptor address\n\nRead-only, reset value `0`. Fields: [`R`](out_eof_des_addr::R)."]
pub type OUT_EOF_DES_ADDR = crate::Reg<out_eof_des_addr::OUT_EOF_DES_ADDR_SPEC>;
#[doc = "The latest SPI DMA eof TX descriptor address"]
pub mod out_eof_des_addr;
#[doc = "Current SPI DMA TX descriptor pointer\n\nRead-only, reset value `0`. Fields: [`R`](outlink_dscr::R)."]
pub type OUTLINK_DSCR = crate::Reg<outlink_dscr::OUTLINK_DSCR_SPEC>;
#[doc = "Current SPI DMA TX descriptor pointer"]
pub mod outlink_dscr;
#[doc = "Next SPI DMA TX descriptor pointer\n\nRead-only, reset value `0`. Fields: [`R`](outlink_dscr_bf0::R)."]
pub type OUTLINK_DSCR_BF0 = crate::Reg<outlink_dscr_bf0::OUTLINK_DSCR_BF0_SPEC>;
#[doc = "Next SPI DMA TX descriptor pointer"]
pub mod outlink_dscr_bf0;
#[doc = "Current SPI DMA TX buffer pointer\n\nRead-only, reset value `0`. Fields: [`R`](outlink_dscr_bf1::R)."]
pub type OUTLINK_DSCR_BF1 = crate::Reg<outlink_dscr_bf1::OUTLINK_DSCR_BF1_SPEC>;
#[doc = "Current SPI DMA TX buffer pointer"]
pub mod outlink_dscr_bf1;
#[doc = "SPI DMA TX status\n\nRead-only, reset value `0x8000_0000`. Fields: [`R`](dma_outstatus::R)."]
pub type DMA_OUTSTATUS = crate::Reg<dma_outstatus::DMA_OUTSTATUS_SPEC>;
#[doc = "SPI DMA TX status"]
pub mod dma_outstatus;
#[doc = "SPI DMA RX status\n\nRead-only, reset value `0x8000_0000`. Fields: [`R`](dma_instatus::R)."]
pub type DMA_INSTATUS = crate::Reg<dma_instatus::DMA_INSTATUS_SPEC>;
#[doc = "SPI DMA RX status"]
pub mod dma_instatus;
#[doc = "Data buffer %s\n\nRead-write, reset value `0`. Fields: [`R`](w::R), [`W`](w::W)."]
pub type W = crate::Reg<w::W_SPEC>;
#[doc = "Data buffer %s"]
pub mod w;
#[doc = "SPI Memory Clock Gate Register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "SPI Memory Clock Gate Register"]
pub mod clock_gate;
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
#[doc = "SPI output delay number configuration\n\nRead-write, reset value `0`. Fields: [`R`](dout_num::R), [`W`](dout_num::W)."]
pub type DOUT_NUM = crate::Reg<dout_num::DOUT_NUM_SPEC>;
#[doc = "SPI output delay number configuration"]
pub mod dout_num;
#[doc = "LCD frame control register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_ctrl::R), [`W`](lcd_ctrl::W)."]
pub type LCD_CTRL = crate::Reg<lcd_ctrl::LCD_CTRL_SPEC>;
#[doc = "LCD frame control register"]
pub mod lcd_ctrl;
#[doc = "LCD frame control1 register\n\nRead-write, reset value `0`. Fields: [`R`](lcd_ctrl1::R), [`W`](lcd_ctrl1::W)."]
pub type LCD_CTRL1 = crate::Reg<lcd_ctrl1::LCD_CTRL1_SPEC>;
#[doc = "LCD frame control1 register"]
pub mod lcd_ctrl1;
#[doc = "LCD frame control2 register\n\nRead-write, reset value `0x0001_0001`. Fields: [`R`](lcd_ctrl2::R), [`W`](lcd_ctrl2::W)."]
pub type LCD_CTRL2 = crate::Reg<lcd_ctrl2::LCD_CTRL2_SPEC>;
#[doc = "LCD frame control2 register"]
pub mod lcd_ctrl2;
#[doc = "LCD delay number\n\nRead-write, reset value `0`. Fields: [`R`](lcd_d_mode::R), [`W`](lcd_d_mode::W)."]
pub type LCD_D_MODE = crate::Reg<lcd_d_mode::LCD_D_MODE_SPEC>;
#[doc = "LCD delay number"]
pub mod lcd_d_mode;
#[doc = "LCD delay mode\n\nRead-write, reset value `0`. Fields: [`R`](lcd_d_num::R), [`W`](lcd_d_num::W)."]
pub type LCD_D_NUM = crate::Reg<lcd_d_num::LCD_D_NUM_SPEC>;
#[doc = "LCD delay mode"]
pub mod lcd_d_num;
pub use crate::aes::{date as reg_date, DATE as REG_DATE};
