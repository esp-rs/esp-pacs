#[doc = "Register `PLC_CONF2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PLC_CONF2` writer"]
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
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn cvsd_seg_mod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:6"]
    #[inline(always)]
    pub fn min_period(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1"]
    #[inline(always)]
    pub fn cvsd_seg_mod(&mut self) -> crate::FieldWriter<'_, PLC_CONF2_SPEC, 2> {
        <crate::FieldWriter<'_, PLC_CONF2_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:6"]
    #[inline(always)]
    pub fn min_period(&mut self) -> crate::FieldWriter<'_, PLC_CONF2_SPEC, 5> {
        <crate::FieldWriter<'_, PLC_CONF2_SPEC, 5>>::new(self, 2)
    }
}
#[doc = "`PLC_CONF2` register"]
pub struct PLC_CONF2_SPEC;
unsafe impl crate::RegisterSpec for PLC_CONF2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x28;
}
