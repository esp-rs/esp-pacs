#[doc = "Register `OUT_RO_PD_CONF_CH0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_RO_PD_CONF_CH0` writer"]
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
    #[doc = "Bit 4 - unused! dma reorder ram power down"]
    #[inline(always)]
    pub fn out_ro_ram_force_pd_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - unused! dma reorder ram power up"]
    #[inline(always)]
    pub fn out_ro_ram_force_pu_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - 1: Force to open the clock and bypass the gate-clock when accessing the RAM in DMA. 0: A gate-clock will be used when accessing the RAM in DMA."]
    #[inline(always)]
    pub fn out_ro_ram_clk_fo_ch(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 4 - unused! dma reorder ram power down"]
    #[inline(always)]
    pub fn out_ro_ram_force_pd_ch(&mut self) -> crate::BitWriter<'_, OUT_RO_PD_CONF_CH0_SPEC> {
        <crate::BitWriter<'_, OUT_RO_PD_CONF_CH0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - unused! dma reorder ram power up"]
    #[inline(always)]
    pub fn out_ro_ram_force_pu_ch(&mut self) -> crate::BitWriter<'_, OUT_RO_PD_CONF_CH0_SPEC> {
        <crate::BitWriter<'_, OUT_RO_PD_CONF_CH0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - 1: Force to open the clock and bypass the gate-clock when accessing the RAM in DMA. 0: A gate-clock will be used when accessing the RAM in DMA."]
    #[inline(always)]
    pub fn out_ro_ram_clk_fo_ch(&mut self) -> crate::BitWriter<'_, OUT_RO_PD_CONF_CH0_SPEC> {
        <crate::BitWriter<'_, OUT_RO_PD_CONF_CH0_SPEC>>::new(self, 6)
    }
}
#[doc = "`OUT_RO_PD_CONF_CH0` register"]
pub struct OUT_RO_PD_CONF_CH0_SPEC;
unsafe impl crate::RegisterSpec for OUT_RO_PD_CONF_CH0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x10;
}
