#[doc = "Register `PAD_COMP_CONFIG_0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_COMP_CONFIG_0` writer"]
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
    pub fn xpd_comp_0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1 to enable external reference from PAD\\[x\\]. 0 to enable internal reference, meanwhile PAD\\[x\\] can be used as a regular GPIO."]
    #[inline(always)]
    pub fn mode_comp_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - internal reference voltage tuning bit. 0V to 0.7*VDDPST step 0.1*VDDPST."]
    #[inline(always)]
    pub fn dref_comp_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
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
    pub fn xpd_comp_0(&mut self) -> crate::BitWriter<'_, PAD_COMP_CONFIG_0_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CONFIG_0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1 to enable external reference from PAD\\[x\\]. 0 to enable internal reference, meanwhile PAD\\[x\\] can be used as a regular GPIO."]
    #[inline(always)]
    pub fn mode_comp_0(&mut self) -> crate::BitWriter<'_, PAD_COMP_CONFIG_0_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CONFIG_0_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:4 - internal reference voltage tuning bit. 0V to 0.7*VDDPST step 0.1*VDDPST."]
    #[inline(always)]
    pub fn dref_comp_0(&mut self) -> crate::FieldWriter<'_, PAD_COMP_CONFIG_0_SPEC, 3> {
        <crate::FieldWriter<'_, PAD_COMP_CONFIG_0_SPEC, 3>>::new(self, 2)
    }
}
#[doc = "`PAD_COMP_CONFIG_0` register"]
pub struct PAD_COMP_CONFIG_0_SPEC;
unsafe impl crate::RegisterSpec for PAD_COMP_CONFIG_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
