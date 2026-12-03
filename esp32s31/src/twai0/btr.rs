#[doc = "Register `BTR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BTR` writer"]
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
    #[doc = "Bits 0:6 - Configures the propagation segment of nominal bit rate. Measurement unit: time quanta"]
    #[inline(always)]
    pub fn prop(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:12 - Configures the phase 1 segment of nominal bit rate. Measurement unit: time quanta"]
    #[inline(always)]
    pub fn ph1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x3f) as u8)
    }
    #[doc = "Bits 13:18 - Configures the phase 2 segment of nominal bit rate. Measurement unit: time quanta"]
    #[inline(always)]
    pub fn ph2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x3f) as u8)
    }
    #[doc = "Bits 19:26 - Configures the baud-rate prescaler of nominal bit rate. Measurement unit: cycle of core clock."]
    #[inline(always)]
    pub fn brp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0xff) as u8)
    }
    #[doc = "Bits 27:31 - Represents the synchronization jump width in nominal bit time. Measurement unit: time quanta"]
    #[inline(always)]
    pub fn sjw(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - Configures the propagation segment of nominal bit rate. Measurement unit: time quanta"]
    #[inline(always)]
    pub fn prop(&mut self) -> crate::FieldWriter<'_, BTR_SPEC, 7> {
        <crate::FieldWriter<'_, BTR_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:12 - Configures the phase 1 segment of nominal bit rate. Measurement unit: time quanta"]
    #[inline(always)]
    pub fn ph1(&mut self) -> crate::FieldWriter<'_, BTR_SPEC, 6> {
        <crate::FieldWriter<'_, BTR_SPEC, 6>>::new(self, 7)
    }
    #[doc = "Bits 13:18 - Configures the phase 2 segment of nominal bit rate. Measurement unit: time quanta"]
    #[inline(always)]
    pub fn ph2(&mut self) -> crate::FieldWriter<'_, BTR_SPEC, 6> {
        <crate::FieldWriter<'_, BTR_SPEC, 6>>::new(self, 13)
    }
    #[doc = "Bits 19:26 - Configures the baud-rate prescaler of nominal bit rate. Measurement unit: cycle of core clock."]
    #[inline(always)]
    pub fn brp(&mut self) -> crate::FieldWriter<'_, BTR_SPEC, 8> {
        <crate::FieldWriter<'_, BTR_SPEC, 8>>::new(self, 19)
    }
    #[doc = "Bits 27:31 - Represents the synchronization jump width in nominal bit time. Measurement unit: time quanta"]
    #[inline(always)]
    pub fn sjw(&mut self) -> crate::FieldWriter<'_, BTR_SPEC, 5> {
        <crate::FieldWriter<'_, BTR_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`BTR` register"]
pub struct BTR_SPEC;
unsafe impl crate::RegisterSpec for BTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1050_a185;
}
