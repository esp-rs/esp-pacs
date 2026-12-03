#[doc = "Register `RTCCALICFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - indicate periodic frequency calculation is done."]
    #[inline(always)]
    pub fn rtc_cali_cycling_data_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 7:31 - When one-shot or periodic frequency calculation is done, read this value to calculate RTC slow clock's frequency."]
    #[inline(always)]
    pub fn rtc_cali_value(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 7) & 0x01ff_ffff)
    }
}
#[doc = "`RTCCALICFG1` register"]
pub struct RTCCALICFG1_SPEC;
unsafe impl crate::RegisterSpec for RTCCALICFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
