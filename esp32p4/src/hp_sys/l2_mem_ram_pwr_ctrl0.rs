#[doc = "Register `L2_MEM_RAM_PWR_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L2_MEM_RAM_PWR_CTRL0` writer"]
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
    #[doc = "Bit 0 - l2ram clk_gating force on"]
    #[inline(always)]
    pub fn reg_l2_mem_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - l2ram clk_gating force on"]
    #[inline(always)]
    pub fn reg_l2_mem_clk_force_on(&mut self) -> crate::BitWriter<'_, L2_MEM_RAM_PWR_CTRL0_SPEC> {
        <crate::BitWriter<'_, L2_MEM_RAM_PWR_CTRL0_SPEC>>::new(self, 0)
    }
}
#[doc = "`L2_MEM_RAM_PWR_CTRL0` register"]
pub struct L2_MEM_RAM_PWR_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for L2_MEM_RAM_PWR_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
