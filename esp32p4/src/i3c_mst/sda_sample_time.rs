#[doc = "Register `SDA_SAMPLE_TIME` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SDA_SAMPLE_TIME` writer"]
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
    #[doc = "Bits 0:8 - It is used to adjust sda sample point when scl high under open drain speed"]
    #[inline(always)]
    pub fn reg_sda_od_sample_time(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:13 - It is used to adjust sda sample point when scl high under push pull speed"]
    #[inline(always)]
    pub fn reg_sda_pp_sample_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - It is used to adjust sda sample point when scl high under open drain speed"]
    #[inline(always)]
    pub fn reg_sda_od_sample_time(
        &mut self,
    ) -> crate::FieldWriter<'_, SDA_SAMPLE_TIME_SPEC, 9, u16> {
        <crate::FieldWriter<'_, SDA_SAMPLE_TIME_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:13 - It is used to adjust sda sample point when scl high under push pull speed"]
    #[inline(always)]
    pub fn reg_sda_pp_sample_time(&mut self) -> crate::FieldWriter<'_, SDA_SAMPLE_TIME_SPEC, 5> {
        <crate::FieldWriter<'_, SDA_SAMPLE_TIME_SPEC, 5>>::new(self, 9)
    }
}
#[doc = "`SDA_SAMPLE_TIME` register"]
pub struct SDA_SAMPLE_TIME_SPEC;
unsafe impl crate::RegisterSpec for SDA_SAMPLE_TIME_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
