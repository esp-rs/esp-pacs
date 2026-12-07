#[doc = "Register `DBIAS_TIMER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DBIAS_TIMER` writer"]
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
    #[doc = "Bit 13 - needs field desc"]
    #[inline(always)]
    pub fn frc_monitor_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - needs field desc"]
    #[inline(always)]
    pub fn period_dbias_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bits 15:30 - needs field desc"]
    #[inline(always)]
    pub fn timer_target(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 15) & 0xffff) as u16)
    }
    #[doc = "Bit 31 - needs field desc"]
    #[inline(always)]
    pub fn timer_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 13 - needs field desc"]
    #[inline(always)]
    pub fn frc_monitor_en(&mut self) -> crate::BitWriter<'_, DBIAS_TIMER_SPEC> {
        <crate::BitWriter<'_, DBIAS_TIMER_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - needs field desc"]
    #[inline(always)]
    pub fn period_dbias_en(&mut self) -> crate::BitWriter<'_, DBIAS_TIMER_SPEC> {
        <crate::BitWriter<'_, DBIAS_TIMER_SPEC>>::new(self, 14)
    }
    #[doc = "Bits 15:30 - needs field desc"]
    #[inline(always)]
    pub fn timer_target(&mut self) -> crate::FieldWriter<'_, DBIAS_TIMER_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DBIAS_TIMER_SPEC, 16, u16>>::new(self, 15)
    }
    #[doc = "Bit 31 - needs field desc"]
    #[inline(always)]
    pub fn timer_en(&mut self) -> crate::BitWriter<'_, DBIAS_TIMER_SPEC> {
        <crate::BitWriter<'_, DBIAS_TIMER_SPEC>>::new(self, 31)
    }
}
#[doc = "`DBIAS_TIMER` register"]
pub struct DBIAS_TIMER_SPEC;
unsafe impl crate::RegisterSpec for DBIAS_TIMER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7fff_a000;
}
