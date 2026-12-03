#[doc = "Register `CACHE_FCTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_FCTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - For SPI0, AXI master access enable, 1: enable, 0:disable."]
    #[inline(always)]
    pub fn axi_req_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - For SPI0, cache read flash with 4 bytes address, 1: enable, 0:disable."]
    #[inline(always)]
    pub fn cache_usr_addr_4byte(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - For SPI0, cache read flash for user define command, 1: enable, 0:disable."]
    #[inline(always)]
    pub fn cache_flash_usr_cmd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - For SPI0 flash, din phase apply 2 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_dio."]
    #[inline(always)]
    pub fn fdin_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - For SPI0 flash, dout phase apply 2 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_dio."]
    #[inline(always)]
    pub fn fdout_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - For SPI0 flash, address phase apply 2 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_dio."]
    #[inline(always)]
    pub fn faddr_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - For SPI0 flash, din phase apply 4 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_qio."]
    #[inline(always)]
    pub fn fdin_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - For SPI0 flash, dout phase apply 4 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_qio."]
    #[inline(always)]
    pub fn fdout_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - For SPI0 flash, address phase apply 4 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_qio."]
    #[inline(always)]
    pub fn faddr_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - To enable SPI0 arbiter weight func while AXI read/write access SPI0 1: enable 0: disable."]
    #[inline(always)]
    pub fn arb_wei_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - To set AXI read priority in SPI0 arbiter. The larger the value, the greater the priority."]
    #[inline(always)]
    pub fn arb_req0_pri(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - To set AXI write priority in SPI0 arbiter. The larger the value, the greater the priority."]
    #[inline(always)]
    pub fn arb_req1_pri(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:15 - To set AXI read priority weight in SPI0 arbiter. While the priority are same, the larger the value, the greater the weight."]
    #[inline(always)]
    pub fn arb_req0_wei(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - To set AXI write priority weight in SPI0 arbiter. While the priority are same, the larger the value, the greater the weight."]
    #[inline(always)]
    pub fn arb_req1_wei(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 30 - Set this bit to check AXI read/write the same address region."]
    #[inline(always)]
    pub fn spi_same_aw_ar_addr_chk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Set this bit to close AXI read/write transfer to MSPI, which means that only SLV_ERR will be replied to BRESP/RRESP."]
    #[inline(always)]
    pub fn spi_close_axi_inf_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - For SPI0, AXI master access enable, 1: enable, 0:disable."]
    #[inline(always)]
    pub fn axi_req_en(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - For SPI0, cache read flash with 4 bytes address, 1: enable, 0:disable."]
    #[inline(always)]
    pub fn cache_usr_addr_4byte(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - For SPI0, cache read flash for user define command, 1: enable, 0:disable."]
    #[inline(always)]
    pub fn cache_flash_usr_cmd(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - For SPI0 flash, din phase apply 2 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_dio."]
    #[inline(always)]
    pub fn fdin_dual(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - For SPI0 flash, dout phase apply 2 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_dio."]
    #[inline(always)]
    pub fn fdout_dual(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - For SPI0 flash, address phase apply 2 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_dio."]
    #[inline(always)]
    pub fn faddr_dual(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - For SPI0 flash, din phase apply 4 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_qio."]
    #[inline(always)]
    pub fn fdin_quad(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - For SPI0 flash, dout phase apply 4 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_qio."]
    #[inline(always)]
    pub fn fdout_quad(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - For SPI0 flash, address phase apply 4 signals. 1: enable 0: disable. The bit is the same with spi_mem_fread_qio."]
    #[inline(always)]
    pub fn faddr_quad(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - To enable SPI0 arbiter weight func while AXI read/write access SPI0 1: enable 0: disable."]
    #[inline(always)]
    pub fn arb_wei_en(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - To set AXI read priority in SPI0 arbiter. The larger the value, the greater the priority."]
    #[inline(always)]
    pub fn arb_req0_pri(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - To set AXI write priority in SPI0 arbiter. The larger the value, the greater the priority."]
    #[inline(always)]
    pub fn arb_req1_pri(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:15 - To set AXI read priority weight in SPI0 arbiter. While the priority are same, the larger the value, the greater the weight."]
    #[inline(always)]
    pub fn arb_req0_wei(&mut self) -> crate::FieldWriter<'_, CACHE_FCTRL_SPEC, 4> {
        <crate::FieldWriter<'_, CACHE_FCTRL_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bits 16:19 - To set AXI write priority weight in SPI0 arbiter. While the priority are same, the larger the value, the greater the weight."]
    #[inline(always)]
    pub fn arb_req1_wei(&mut self) -> crate::FieldWriter<'_, CACHE_FCTRL_SPEC, 4> {
        <crate::FieldWriter<'_, CACHE_FCTRL_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bit 30 - Set this bit to check AXI read/write the same address region."]
    #[inline(always)]
    pub fn spi_same_aw_ar_addr_chk_en(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Set this bit to close AXI read/write transfer to MSPI, which means that only SLV_ERR will be replied to BRESP/RRESP."]
    #[inline(always)]
    pub fn spi_close_axi_inf_en(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`CACHE_FCTRL` register"]
pub struct CACHE_FCTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_FCTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc000_0000;
}
