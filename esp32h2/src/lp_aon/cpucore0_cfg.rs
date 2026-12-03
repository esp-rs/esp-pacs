#[doc = "Register `CPUCORE0_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPUCORE0_CFG` writer"]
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn cpu_core0_sw_stall(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn cpu_core0_ocd_halt_on_reset(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn cpu_core0_stat_vector_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn cpu_core0_dreset_mask(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn cpu_core0_sw_stall(&mut self) -> crate::FieldWriter<'_, CPUCORE0_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, CPUCORE0_CFG_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn cpu_core0_sw_reset(&mut self) -> crate::BitWriter<'_, CPUCORE0_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE0_CFG_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn cpu_core0_ocd_halt_on_reset(&mut self) -> crate::BitWriter<'_, CPUCORE0_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE0_CFG_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn cpu_core0_stat_vector_sel(&mut self) -> crate::BitWriter<'_, CPUCORE0_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE0_CFG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn cpu_core0_dreset_mask(&mut self) -> crate::BitWriter<'_, CPUCORE0_CFG_SPEC> {
        <crate::BitWriter<'_, CPUCORE0_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`CPUCORE0_CFG` register"]
pub struct CPUCORE0_CFG_SPEC;
unsafe impl crate::RegisterSpec for CPUCORE0_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000_0000;
}
