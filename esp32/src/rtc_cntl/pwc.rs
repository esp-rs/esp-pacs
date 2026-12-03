#[doc = "Register `PWC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PWC` writer"]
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
    #[doc = "Bit 0 - Fast RTC memory force no ISO"]
    #[inline(always)]
    pub fn fastmem_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Fast RTC memory force ISO"]
    #[inline(always)]
    pub fn fastmem_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - RTC memory force no ISO"]
    #[inline(always)]
    pub fn slowmem_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - RTC memory force ISO"]
    #[inline(always)]
    pub fn slowmem_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - rtc_peri force ISO"]
    #[inline(always)]
    pub fn force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - rtc_peri force no ISO"]
    #[inline(always)]
    pub fn force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - 1: Fast RTC memory PD following CPU 0: fast RTC memory PD following RTC state machine"]
    #[inline(always)]
    pub fn fastmem_folw_cpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Fast RTC memory force PD"]
    #[inline(always)]
    pub fn fastmem_force_lpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Fast RTC memory force no PD"]
    #[inline(always)]
    pub fn fastmem_force_lpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - 1: RTC memory PD following CPU 0: RTC memory PD following RTC state machine"]
    #[inline(always)]
    pub fn slowmem_folw_cpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - RTC memory force PD"]
    #[inline(always)]
    pub fn slowmem_force_lpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - RTC memory force no PD"]
    #[inline(always)]
    pub fn slowmem_force_lpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Fast RTC memory force power down"]
    #[inline(always)]
    pub fn fastmem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Fast RTC memory force power up"]
    #[inline(always)]
    pub fn fastmem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - enable power down fast RTC memory in sleep"]
    #[inline(always)]
    pub fn fastmem_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - RTC memory force power down"]
    #[inline(always)]
    pub fn slowmem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - RTC memory force power up"]
    #[inline(always)]
    pub fn slowmem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - enable power down RTC memory in sleep"]
    #[inline(always)]
    pub fn slowmem_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - rtc_peri force power down"]
    #[inline(always)]
    pub fn force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - rtc_peri force power up"]
    #[inline(always)]
    pub fn force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - enable power down rtc_peri in sleep"]
    #[inline(always)]
    pub fn pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Fast RTC memory force no ISO"]
    #[inline(always)]
    pub fn fastmem_force_noiso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Fast RTC memory force ISO"]
    #[inline(always)]
    pub fn fastmem_force_iso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - RTC memory force no ISO"]
    #[inline(always)]
    pub fn slowmem_force_noiso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - RTC memory force ISO"]
    #[inline(always)]
    pub fn slowmem_force_iso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - rtc_peri force ISO"]
    #[inline(always)]
    pub fn force_iso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - rtc_peri force no ISO"]
    #[inline(always)]
    pub fn force_noiso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - 1: Fast RTC memory PD following CPU 0: fast RTC memory PD following RTC state machine"]
    #[inline(always)]
    pub fn fastmem_folw_cpu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Fast RTC memory force PD"]
    #[inline(always)]
    pub fn fastmem_force_lpd(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Fast RTC memory force no PD"]
    #[inline(always)]
    pub fn fastmem_force_lpu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - 1: RTC memory PD following CPU 0: RTC memory PD following RTC state machine"]
    #[inline(always)]
    pub fn slowmem_folw_cpu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - RTC memory force PD"]
    #[inline(always)]
    pub fn slowmem_force_lpd(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - RTC memory force no PD"]
    #[inline(always)]
    pub fn slowmem_force_lpu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Fast RTC memory force power down"]
    #[inline(always)]
    pub fn fastmem_force_pd(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Fast RTC memory force power up"]
    #[inline(always)]
    pub fn fastmem_force_pu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - enable power down fast RTC memory in sleep"]
    #[inline(always)]
    pub fn fastmem_pd_en(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - RTC memory force power down"]
    #[inline(always)]
    pub fn slowmem_force_pd(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - RTC memory force power up"]
    #[inline(always)]
    pub fn slowmem_force_pu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - enable power down RTC memory in sleep"]
    #[inline(always)]
    pub fn slowmem_pd_en(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - rtc_peri force power down"]
    #[inline(always)]
    pub fn force_pd(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - rtc_peri force power up"]
    #[inline(always)]
    pub fn force_pu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - enable power down rtc_peri in sleep"]
    #[inline(always)]
    pub fn pd_en(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 20)
    }
}
#[doc = "`PWC` register"]
pub struct PWC_SPEC;
unsafe impl crate::RegisterSpec for PWC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_2925;
}
