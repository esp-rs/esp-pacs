#[doc = "Register `BF_GAU0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BF_GAU0` writer"]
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
    #[doc = "Bits 0:3 - this field configures index 21 of gausian template"]
    #[inline(always)]
    pub fn gau_template21(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - this field configures index 20 of gausian template"]
    #[inline(always)]
    pub fn gau_template20(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - this field configures index 12 of gausian template"]
    #[inline(always)]
    pub fn gau_template12(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - this field configures index 11 of gausian template"]
    #[inline(always)]
    pub fn gau_template11(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - this field configures index 10 of gausian template"]
    #[inline(always)]
    pub fn gau_template10(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - this field configures index 02 of gausian template"]
    #[inline(always)]
    pub fn gau_template02(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - this field configures index 01 of gausian template"]
    #[inline(always)]
    pub fn gau_template01(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - this field configures index 00 of gausian template"]
    #[inline(always)]
    pub fn gau_template00(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - this field configures index 21 of gausian template"]
    #[inline(always)]
    pub fn gau_template21(&mut self) -> crate::FieldWriter<'_, BF_GAU0_SPEC, 4> {
        <crate::FieldWriter<'_, BF_GAU0_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - this field configures index 20 of gausian template"]
    #[inline(always)]
    pub fn gau_template20(&mut self) -> crate::FieldWriter<'_, BF_GAU0_SPEC, 4> {
        <crate::FieldWriter<'_, BF_GAU0_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - this field configures index 12 of gausian template"]
    #[inline(always)]
    pub fn gau_template12(&mut self) -> crate::FieldWriter<'_, BF_GAU0_SPEC, 4> {
        <crate::FieldWriter<'_, BF_GAU0_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15 - this field configures index 11 of gausian template"]
    #[inline(always)]
    pub fn gau_template11(&mut self) -> crate::FieldWriter<'_, BF_GAU0_SPEC, 4> {
        <crate::FieldWriter<'_, BF_GAU0_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bits 16:19 - this field configures index 10 of gausian template"]
    #[inline(always)]
    pub fn gau_template10(&mut self) -> crate::FieldWriter<'_, BF_GAU0_SPEC, 4> {
        <crate::FieldWriter<'_, BF_GAU0_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bits 20:23 - this field configures index 02 of gausian template"]
    #[inline(always)]
    pub fn gau_template02(&mut self) -> crate::FieldWriter<'_, BF_GAU0_SPEC, 4> {
        <crate::FieldWriter<'_, BF_GAU0_SPEC, 4>>::new(self, 20)
    }
    #[doc = "Bits 24:27 - this field configures index 01 of gausian template"]
    #[inline(always)]
    pub fn gau_template01(&mut self) -> crate::FieldWriter<'_, BF_GAU0_SPEC, 4> {
        <crate::FieldWriter<'_, BF_GAU0_SPEC, 4>>::new(self, 24)
    }
    #[doc = "Bits 28:31 - this field configures index 00 of gausian template"]
    #[inline(always)]
    pub fn gau_template00(&mut self) -> crate::FieldWriter<'_, BF_GAU0_SPEC, 4> {
        <crate::FieldWriter<'_, BF_GAU0_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`BF_GAU0` register"]
pub struct BF_GAU0_SPEC;
unsafe impl crate::RegisterSpec for BF_GAU0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
