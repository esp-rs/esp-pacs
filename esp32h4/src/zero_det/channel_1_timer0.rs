#[doc = "Register `CHANNEL_1_TIMER0` reader"]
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
    #[doc = "Bits 0:31 - record the time while detect the frist zero det int in channel 1"]
    #[inline(always)]
    pub fn channel_1_timer0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CHANNEL_1_TIMER0` register"]
pub struct CHANNEL_1_TIMER0_SPEC;
unsafe impl crate::RegisterSpec for CHANNEL_1_TIMER0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
