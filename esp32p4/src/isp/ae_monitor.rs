#[doc = "Register `AE_MONITOR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AE_MONITOR` writer"]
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
    #[doc = "Bits 0:7 - this field configures the lower lum threshold of ae monitor"]
    #[inline(always)]
    pub fn tl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures the higher lum threshold of ae monitor"]
    #[inline(always)]
    pub fn th(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:21 - this field cnfigures ae monitor frame period"]
    #[inline(always)]
    pub fn period(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - this field configures the lower lum threshold of ae monitor"]
    #[inline(always)]
    pub fn tl(&mut self) -> crate::FieldWriter<'_, AE_MONITOR_SPEC, 8> {
        <crate::FieldWriter<'_, AE_MONITOR_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures the higher lum threshold of ae monitor"]
    #[inline(always)]
    pub fn th(&mut self) -> crate::FieldWriter<'_, AE_MONITOR_SPEC, 8> {
        <crate::FieldWriter<'_, AE_MONITOR_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:21 - this field cnfigures ae monitor frame period"]
    #[inline(always)]
    pub fn period(&mut self) -> crate::FieldWriter<'_, AE_MONITOR_SPEC, 6> {
        <crate::FieldWriter<'_, AE_MONITOR_SPEC, 6>>::new(self, 16)
    }
}
#[doc = "`AE_MONITOR` register"]
pub struct AE_MONITOR_SPEC;
unsafe impl crate::RegisterSpec for AE_MONITOR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
