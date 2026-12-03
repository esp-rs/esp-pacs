#[doc = "Register `CPU_RESET` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_RESET` writer"]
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
    #[doc = "Bits 22:24 - need_des"]
    #[inline(always)]
    pub fn rtc_wdt_cpu_reset_length(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn rtc_wdt_cpu_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:30 - need_des"]
    #[inline(always)]
    pub fn cpu_stall_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x1f) as u8)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn cpu_stall_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 22:24 - need_des"]
    #[inline(always)]
    pub fn rtc_wdt_cpu_reset_length(&mut self) -> crate::FieldWriter<'_, CPU_RESET_SPEC, 3> {
        <crate::FieldWriter<'_, CPU_RESET_SPEC, 3>>::new(self, 22)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn rtc_wdt_cpu_reset_en(&mut self) -> crate::BitWriter<'_, CPU_RESET_SPEC> {
        <crate::BitWriter<'_, CPU_RESET_SPEC>>::new(self, 25)
    }
    #[doc = "Bits 26:30 - need_des"]
    #[inline(always)]
    pub fn cpu_stall_wait(&mut self) -> crate::FieldWriter<'_, CPU_RESET_SPEC, 5> {
        <crate::FieldWriter<'_, CPU_RESET_SPEC, 5>>::new(self, 26)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn cpu_stall_en(&mut self) -> crate::BitWriter<'_, CPU_RESET_SPEC> {
        <crate::BitWriter<'_, CPU_RESET_SPEC>>::new(self, 31)
    }
}
#[doc = "`CPU_RESET` register"]
pub struct CPU_RESET_SPEC;
unsafe impl crate::RegisterSpec for CPU_RESET_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0440_0000;
}
