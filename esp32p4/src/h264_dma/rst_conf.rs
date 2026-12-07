#[doc = "Register `RST_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RST_CONF` writer"]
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
    #[doc = "Bit 0 - Write 1 then write 0 to this bit to reset axi master read data FIFO."]
    #[inline(always)]
    pub fn inter_axim_rd_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 then write 0 to this bit to reset axi master write data FIFO."]
    #[inline(always)]
    pub fn inter_axim_wr_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Write 1 then write 0 to this bit to reset axi master read data FIFO."]
    #[inline(always)]
    pub fn exter_axim_rd_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Write 1 then write 0 to this bit to reset axi master write data FIFO."]
    #[inline(always)]
    pub fn exter_axim_wr_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - 1'h1: Force clock on for register. 1'h0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 then write 0 to this bit to reset axi master read data FIFO."]
    #[inline(always)]
    pub fn inter_axim_rd_rst(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 then write 0 to this bit to reset axi master write data FIFO."]
    #[inline(always)]
    pub fn inter_axim_wr_rst(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 then write 0 to this bit to reset axi master read data FIFO."]
    #[inline(always)]
    pub fn exter_axim_rd_rst(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 then write 0 to this bit to reset axi master write data FIFO."]
    #[inline(always)]
    pub fn exter_axim_wr_rst(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - 1'h1: Force clock on for register. 1'h0: Support clock only when application writes registers."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, RST_CONF_SPEC> {
        <crate::BitWriter<'_, RST_CONF_SPEC>>::new(self, 4)
    }
}
#[doc = "`RST_CONF` register"]
pub struct RST_CONF_SPEC;
unsafe impl crate::RegisterSpec for RST_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
