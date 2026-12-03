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
    #[doc = "Bit 0 - Set this bit to disable the force isolation to the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to force isolate the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to disable the force isolation to the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to force isolate the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to force isolate the RTC peripherals."]
    #[inline(always)]
    pub fn force_iso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to disable the force isolation to the RTC peripherals."]
    #[inline(always)]
    pub fn force_noiso(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set 1 to FPD the RTC fast memory when the CPU is powered down. Set 0 to FPD the RTC fast memory when the RTC main state machine is powered down."]
    #[inline(always)]
    pub fn fastmem_folw_cpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set this bit to force not retain the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_lpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set this bit to force retain the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_lpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set 1 to FPD the RTC slow memory when the CPU is powered down. Set 0 to FPD the RTC slow memory when the RTC main state machine is powered down."]
    #[inline(always)]
    pub fn slowmem_folw_cpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set this bit to force not retain the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_lpd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set this bit to force retain the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_lpu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to FPD the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Set this bit to FPU the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Set this bit to enable PD for the RTC fast memory in sleep."]
    #[inline(always)]
    pub fn fastmem_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Set this bit to FPD the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Set this bit to FPU the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Set this bit to enable PD for the RTC slow memory in sleep."]
    #[inline(always)]
    pub fn slowmem_pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Set this bit to FPD the RTC peripherals."]
    #[inline(always)]
    pub fn force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Set this bit to FPU the RTC peripherals."]
    #[inline(always)]
    pub fn force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Set this bit to enable PD for the RTC peripherals in sleep."]
    #[inline(always)]
    pub fn pd_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Set this bit the force hold the RTC GPIOs."]
    #[inline(always)]
    pub fn pad_force_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to disable the force isolation to the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_noiso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to force isolate the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_iso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to disable the force isolation to the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_noiso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to force isolate the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_iso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to force isolate the RTC peripherals."]
    #[inline(always)]
    pub fn force_iso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to disable the force isolation to the RTC peripherals."]
    #[inline(always)]
    pub fn force_noiso(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set 1 to FPD the RTC fast memory when the CPU is powered down. Set 0 to FPD the RTC fast memory when the RTC main state machine is powered down."]
    #[inline(always)]
    pub fn fastmem_folw_cpu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set this bit to force not retain the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_lpd(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Set this bit to force retain the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_lpu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set 1 to FPD the RTC slow memory when the CPU is powered down. Set 0 to FPD the RTC slow memory when the RTC main state machine is powered down."]
    #[inline(always)]
    pub fn slowmem_folw_cpu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to force not retain the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_lpd(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to force retain the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_lpu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to FPD the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_pd(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Set this bit to FPU the RTC fast memory."]
    #[inline(always)]
    pub fn fastmem_force_pu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Set this bit to enable PD for the RTC fast memory in sleep."]
    #[inline(always)]
    pub fn fastmem_pd_en(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Set this bit to FPD the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_pd(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Set this bit to FPU the RTC slow memory."]
    #[inline(always)]
    pub fn slowmem_force_pu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Set this bit to enable PD for the RTC slow memory in sleep."]
    #[inline(always)]
    pub fn slowmem_pd_en(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Set this bit to FPD the RTC peripherals."]
    #[inline(always)]
    pub fn force_pd(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Set this bit to FPU the RTC peripherals."]
    #[inline(always)]
    pub fn force_pu(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Set this bit to enable PD for the RTC peripherals in sleep."]
    #[inline(always)]
    pub fn pd_en(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Set this bit the force hold the RTC GPIOs."]
    #[inline(always)]
    pub fn pad_force_hold(&mut self) -> crate::BitWriter<'_, PWC_SPEC> {
        <crate::BitWriter<'_, PWC_SPEC>>::new(self, 21)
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
