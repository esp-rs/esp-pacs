#[doc = "Register `C%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `C%s` writer"]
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
    #[doc = "Bits 0:7 - choose c0 quntization table id (TBD)"]
    #[inline(always)]
    pub fn dqt_tbl_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:11 - vertical sampling factor of c0"]
    #[inline(always)]
    pub fn y_factor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - horizontal sampling factor of c0"]
    #[inline(always)]
    pub fn x_factor(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:23 - the identifier of c0"]
    #[inline(always)]
    pub fn id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - choose c0 quntization table id (TBD)"]
    #[inline(always)]
    pub fn dqt_tbl_sel(&mut self) -> crate::FieldWriter<'_, C_SPEC, 8> {
        <crate::FieldWriter<'_, C_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:11 - vertical sampling factor of c0"]
    #[inline(always)]
    pub fn y_factor(&mut self) -> crate::FieldWriter<'_, C_SPEC, 4> {
        <crate::FieldWriter<'_, C_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15 - horizontal sampling factor of c0"]
    #[inline(always)]
    pub fn x_factor(&mut self) -> crate::FieldWriter<'_, C_SPEC, 4> {
        <crate::FieldWriter<'_, C_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bits 16:23 - the identifier of c0"]
    #[inline(always)]
    pub fn id(&mut self) -> crate::FieldWriter<'_, C_SPEC, 8> {
        <crate::FieldWriter<'_, C_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`C%s` register"]
pub struct C_SPEC;
unsafe impl crate::RegisterSpec for C_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1100;
}
