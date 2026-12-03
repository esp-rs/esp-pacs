#[doc = "Register `CLK_CONF_FORCE_ON` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_CONF_FORCE_ON` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn clk_wifipwr_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn clk_coex_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn clk_i2c_mst_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn clk_lp_timer_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn clk_agc_mem_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn clk_pbus_mem_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn clk_chan_freq_mem_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn clk_agc_dcmem_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn clk_bcmem_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn clk_i2c_mst_mem_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn clk_wifipwr_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn clk_coex_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn clk_i2c_mst_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn clk_lp_timer_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn clk_agc_mem_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn clk_pbus_mem_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn clk_chan_freq_mem_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn clk_agc_dcmem_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn clk_bcmem_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn clk_i2c_mst_mem_fo(&mut self) -> crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, CLK_CONF_FORCE_ON_SPEC>>::new(self, 9)
    }
}
#[doc = "`CLK_CONF_FORCE_ON` register"]
pub struct CLK_CONF_FORCE_ON_SPEC;
unsafe impl crate::RegisterSpec for CLK_CONF_FORCE_ON_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
