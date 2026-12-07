#[doc = "Register `TIMER%s_CNT_CAP` reader"]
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
    #[doc = "Bits 0:19 - Represents the captured LEDC timer%s count value."]
    #[inline(always)]
    pub fn timer_cnt_cap(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
}
#[doc = "`TIMER%s_CNT_CAP` register"]
pub struct TIMER_CNT_CAP_SPEC;
unsafe impl crate::RegisterSpec for TIMER_CNT_CAP_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
