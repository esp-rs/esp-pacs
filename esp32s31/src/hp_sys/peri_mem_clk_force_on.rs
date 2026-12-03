#[doc = "Register `PERI_MEM_CLK_FORCE_ON` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_MEM_CLK_FORCE_ON` writer"]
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
    #[doc = "Bit 0 - Set this bit to force on mem clk in rmt"]
    #[inline(always)]
    pub fn rmt_mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to force on tx mem clk in bitscrambler"]
    #[inline(always)]
    pub fn bitscrambler_tx_mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to force on rx mem clk in bitscrambler"]
    #[inline(always)]
    pub fn bitscrambler_rx_mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to force on mem clk in gdma"]
    #[inline(always)]
    pub fn gdma_mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to force on mem clk in rmt"]
    #[inline(always)]
    pub fn rmt_mem_clk_force_on(&mut self) -> crate::BitWriter<'_, PERI_MEM_CLK_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, PERI_MEM_CLK_FORCE_ON_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to force on tx mem clk in bitscrambler"]
    #[inline(always)]
    pub fn bitscrambler_tx_mem_clk_force_on(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_MEM_CLK_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, PERI_MEM_CLK_FORCE_ON_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to force on rx mem clk in bitscrambler"]
    #[inline(always)]
    pub fn bitscrambler_rx_mem_clk_force_on(
        &mut self,
    ) -> crate::BitWriter<'_, PERI_MEM_CLK_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, PERI_MEM_CLK_FORCE_ON_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to force on mem clk in gdma"]
    #[inline(always)]
    pub fn gdma_mem_clk_force_on(&mut self) -> crate::BitWriter<'_, PERI_MEM_CLK_FORCE_ON_SPEC> {
        <crate::BitWriter<'_, PERI_MEM_CLK_FORCE_ON_SPEC>>::new(self, 3)
    }
}
#[doc = "`PERI_MEM_CLK_FORCE_ON` register"]
pub struct PERI_MEM_CLK_FORCE_ON_SPEC;
unsafe impl crate::RegisterSpec for PERI_MEM_CLK_FORCE_ON_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
