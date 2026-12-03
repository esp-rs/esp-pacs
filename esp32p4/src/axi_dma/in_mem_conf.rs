#[doc = "Register `IN_MEM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_MEM_CONF` writer"]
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
    #[doc = "Bit 0 - 1: Force to open the clock and bypass the gate-clock when accessing the RAM in AXI_DMA. 0: A gate-clock will be used when accessing the RAM in AXI_DMA."]
    #[inline(always)]
    pub fn in_mem_clk_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Force power up ram"]
    #[inline(always)]
    pub fn in_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Force power down ram"]
    #[inline(always)]
    pub fn in_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - 1: Force to open the clock and bypass the gate-clock when accessing the RAM in AXI_DMA. 0: A gate-clock will be used when accessing the RAM in AXI_DMA."]
    #[inline(always)]
    pub fn out_mem_clk_force_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Force power up ram"]
    #[inline(always)]
    pub fn out_mem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Force power down ram"]
    #[inline(always)]
    pub fn out_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1: Force to open the clock and bypass the gate-clock when accessing the RAM in AXI_DMA. 0: A gate-clock will be used when accessing the RAM in AXI_DMA."]
    #[inline(always)]
    pub fn in_mem_clk_force_en(&mut self) -> crate::BitWriter<'_, IN_MEM_CONF_SPEC> {
        <crate::BitWriter<'_, IN_MEM_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Force power up ram"]
    #[inline(always)]
    pub fn in_mem_force_pu(&mut self) -> crate::BitWriter<'_, IN_MEM_CONF_SPEC> {
        <crate::BitWriter<'_, IN_MEM_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Force power down ram"]
    #[inline(always)]
    pub fn in_mem_force_pd(&mut self) -> crate::BitWriter<'_, IN_MEM_CONF_SPEC> {
        <crate::BitWriter<'_, IN_MEM_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - 1: Force to open the clock and bypass the gate-clock when accessing the RAM in AXI_DMA. 0: A gate-clock will be used when accessing the RAM in AXI_DMA."]
    #[inline(always)]
    pub fn out_mem_clk_force_en(&mut self) -> crate::BitWriter<'_, IN_MEM_CONF_SPEC> {
        <crate::BitWriter<'_, IN_MEM_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Force power up ram"]
    #[inline(always)]
    pub fn out_mem_force_pu(&mut self) -> crate::BitWriter<'_, IN_MEM_CONF_SPEC> {
        <crate::BitWriter<'_, IN_MEM_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Force power down ram"]
    #[inline(always)]
    pub fn out_mem_force_pd(&mut self) -> crate::BitWriter<'_, IN_MEM_CONF_SPEC> {
        <crate::BitWriter<'_, IN_MEM_CONF_SPEC>>::new(self, 5)
    }
}
#[doc = "`IN_MEM_CONF` register"]
pub struct IN_MEM_CONF_SPEC;
unsafe impl crate::RegisterSpec for IN_MEM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
