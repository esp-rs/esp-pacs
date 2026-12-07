#[doc = "Register `HPCORE0_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HPCORE0_CTRL0` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn core0_clic_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn core0_cpu_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn core0_global_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn core0_force_norst(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn core0_clic_clk_en(&mut self) -> crate::BitWriter<'_, HPCORE0_CTRL0_SPEC> {
        <crate::BitWriter<'_, HPCORE0_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn core0_cpu_clk_en(&mut self) -> crate::BitWriter<'_, HPCORE0_CTRL0_SPEC> {
        <crate::BitWriter<'_, HPCORE0_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn core0_global_rst_en(&mut self) -> crate::BitWriter<'_, HPCORE0_CTRL0_SPEC> {
        <crate::BitWriter<'_, HPCORE0_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn core0_force_norst(&mut self) -> crate::BitWriter<'_, HPCORE0_CTRL0_SPEC> {
        <crate::BitWriter<'_, HPCORE0_CTRL0_SPEC>>::new(self, 3)
    }
}
#[doc = "`HPCORE0_CTRL0` register"]
pub struct HPCORE0_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for HPCORE0_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
