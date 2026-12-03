#[doc = "Register `PAD_COMP_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_COMP_CONFIG` writer"]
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
    #[doc = "Bit 0 - Pad compare enable bit."]
    #[inline(always)]
    pub fn xpd_comp(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1 to enable external reference from PAD\\[0\\]. 0 to enable internal reference, meanwhile PAD\\[0\\] can be used as a regular GPIO."]
    #[inline(always)]
    pub fn mode_comp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - internal reference voltage tuning bit. 0V to 0.7*VDDPST step 0.1*VDDPST."]
    #[inline(always)]
    pub fn dref_comp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bits 5:6 - Zero Detect mode select."]
    #[inline(always)]
    pub fn zero_det_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Pad compare enable bit."]
    #[inline(always)]
    pub fn xpd_comp(&mut self) -> crate::BitWriter<'_, PAD_COMP_CONFIG_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CONFIG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1 to enable external reference from PAD\\[0\\]. 0 to enable internal reference, meanwhile PAD\\[0\\] can be used as a regular GPIO."]
    #[inline(always)]
    pub fn mode_comp(&mut self) -> crate::BitWriter<'_, PAD_COMP_CONFIG_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CONFIG_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:4 - internal reference voltage tuning bit. 0V to 0.7*VDDPST step 0.1*VDDPST."]
    #[inline(always)]
    pub fn dref_comp(&mut self) -> crate::FieldWriter<'_, PAD_COMP_CONFIG_SPEC, 3> {
        <crate::FieldWriter<'_, PAD_COMP_CONFIG_SPEC, 3>>::new(self, 2)
    }
    #[doc = "Bits 5:6 - Zero Detect mode select."]
    #[inline(always)]
    pub fn zero_det_mode(&mut self) -> crate::FieldWriter<'_, PAD_COMP_CONFIG_SPEC, 2> {
        <crate::FieldWriter<'_, PAD_COMP_CONFIG_SPEC, 2>>::new(self, 5)
    }
}
#[doc = "`PAD_COMP_CONFIG` register"]
pub struct PAD_COMP_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for PAD_COMP_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
