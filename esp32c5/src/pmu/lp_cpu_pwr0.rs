#[doc = "Register `LP_CPU_PWR0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_CPU_PWR0` writer"]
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
    pub fn lp_cpu_waiti_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_stall_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 18 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_force_stall(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_waiti_flag_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_stall_flag_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bits 21:28 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_stall_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0xff) as u8)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_stall_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_bypass_intr_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 18 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_force_stall(&mut self) -> crate::BitWriter<'_, LP_CPU_PWR0_SPEC> {
        <crate::BitWriter<'_, LP_CPU_PWR0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_waiti_flag_en(&mut self) -> crate::BitWriter<'_, LP_CPU_PWR0_SPEC> {
        <crate::BitWriter<'_, LP_CPU_PWR0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_stall_flag_en(&mut self) -> crate::BitWriter<'_, LP_CPU_PWR0_SPEC> {
        <crate::BitWriter<'_, LP_CPU_PWR0_SPEC>>::new(self, 20)
    }
    #[doc = "Bits 21:28 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_stall_wait(&mut self) -> crate::FieldWriter<'_, LP_CPU_PWR0_SPEC, 8> {
        <crate::FieldWriter<'_, LP_CPU_PWR0_SPEC, 8>>::new(self, 21)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_stall_en(&mut self) -> crate::BitWriter<'_, LP_CPU_PWR0_SPEC> {
        <crate::BitWriter<'_, LP_CPU_PWR0_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_reset_en(&mut self) -> crate::BitWriter<'_, LP_CPU_PWR0_SPEC> {
        <crate::BitWriter<'_, LP_CPU_PWR0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_slp_bypass_intr_en(&mut self) -> crate::BitWriter<'_, LP_CPU_PWR0_SPEC> {
        <crate::BitWriter<'_, LP_CPU_PWR0_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_CPU_PWR0` register"]
pub struct LP_CPU_PWR0_SPEC;
unsafe impl crate::RegisterSpec for LP_CPU_PWR0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1ff0_0000;
}
