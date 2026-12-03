#[doc = "Register `LP_CPU_PWR1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_CPU_PWR1` writer"]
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
    #[doc = "Bits 0:15 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_wakeup_en(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_wakeup_en(&mut self) -> crate::FieldWriter<'_, LP_CPU_PWR1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, LP_CPU_PWR1_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_sleep_req(&mut self) -> crate::BitWriter<'_, LP_CPU_PWR1_SPEC> {
        <crate::BitWriter<'_, LP_CPU_PWR1_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_CPU_PWR1` register"]
pub struct LP_CPU_PWR1_SPEC;
unsafe impl crate::RegisterSpec for LP_CPU_PWR1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
