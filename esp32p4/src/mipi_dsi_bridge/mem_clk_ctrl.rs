#[doc = "Register `MEM_CLK_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_CLK_CTRL` writer"]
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
    #[doc = "Bit 0 - this bit configures the clock force on of dsi_bridge fifo memory. 0: disable, 1: force on"]
    #[inline(always)]
    pub fn dsi_bridge_mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - this bit configures the clock force on of dpi fifo memory. 0: disable, 1: force on"]
    #[inline(always)]
    pub fn dsi_mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this bit configures the clock force on of dsi_bridge fifo memory. 0: disable, 1: force on"]
    #[inline(always)]
    pub fn dsi_bridge_mem_clk_force_on(&mut self) -> crate::BitWriter<'_, MEM_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CLK_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this bit configures the clock force on of dpi fifo memory. 0: disable, 1: force on"]
    #[inline(always)]
    pub fn dsi_mem_clk_force_on(&mut self) -> crate::BitWriter<'_, MEM_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CLK_CTRL_SPEC>>::new(self, 1)
    }
}
#[doc = "`MEM_CLK_CTRL` register"]
pub struct MEM_CLK_CTRL_SPEC;
unsafe impl crate::RegisterSpec for MEM_CLK_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
