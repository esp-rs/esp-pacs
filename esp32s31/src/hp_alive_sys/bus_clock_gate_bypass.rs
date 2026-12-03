#[doc = "Register `BUS_CLOCK_GATE_BYPASS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BUS_CLOCK_GATE_BYPASS` writer"]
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
    #[doc = "Bit 0 - Set 1 to bypass the clock gating for ahb bus"]
    #[inline(always)]
    pub fn ahb_clk_gating_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 1 to bypass the clock gating for apb bus"]
    #[inline(always)]
    pub fn apb_clk_gating_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set 1 to bypass the clock gating for axi bus"]
    #[inline(always)]
    pub fn axi_clk_gating_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set 1 to bypass the clock gating for mem bus"]
    #[inline(always)]
    pub fn mem_clk_gating_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set 1 to bypass the clock gating for ahb mtx"]
    #[inline(always)]
    pub fn ahb_mtx_clk_gating_bypass(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Set 1 to bypass the clock gating for ahb bus"]
    #[inline(always)]
    pub fn ahb_clk_gating_bypass(&mut self) -> crate::BitWriter<'_, BUS_CLOCK_GATE_BYPASS_SPEC> {
        <crate::BitWriter<'_, BUS_CLOCK_GATE_BYPASS_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 1 to bypass the clock gating for apb bus"]
    #[inline(always)]
    pub fn apb_clk_gating_bypass(&mut self) -> crate::BitWriter<'_, BUS_CLOCK_GATE_BYPASS_SPEC> {
        <crate::BitWriter<'_, BUS_CLOCK_GATE_BYPASS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set 1 to bypass the clock gating for axi bus"]
    #[inline(always)]
    pub fn axi_clk_gating_bypass(&mut self) -> crate::BitWriter<'_, BUS_CLOCK_GATE_BYPASS_SPEC> {
        <crate::BitWriter<'_, BUS_CLOCK_GATE_BYPASS_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set 1 to bypass the clock gating for mem bus"]
    #[inline(always)]
    pub fn mem_clk_gating_bypass(&mut self) -> crate::BitWriter<'_, BUS_CLOCK_GATE_BYPASS_SPEC> {
        <crate::BitWriter<'_, BUS_CLOCK_GATE_BYPASS_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set 1 to bypass the clock gating for ahb mtx"]
    #[inline(always)]
    pub fn ahb_mtx_clk_gating_bypass(
        &mut self,
    ) -> crate::BitWriter<'_, BUS_CLOCK_GATE_BYPASS_SPEC> {
        <crate::BitWriter<'_, BUS_CLOCK_GATE_BYPASS_SPEC>>::new(self, 4)
    }
}
#[doc = "`BUS_CLOCK_GATE_BYPASS` register"]
pub struct BUS_CLOCK_GATE_BYPASS_SPEC;
unsafe impl crate::RegisterSpec for BUS_CLOCK_GATE_BYPASS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1f;
}
