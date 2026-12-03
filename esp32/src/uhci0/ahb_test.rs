#[doc = "Register `AHB_TEST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_TEST` writer"]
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
    #[doc = "Bits 0:2 - bit2 is ahb bus test enable ,bit1 is used to choose wrtie(1) or read(0) mode. bit0 is used to choose test only once(1) or continue(0)"]
    #[inline(always)]
    pub fn ahb_testmode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:5 - The two bits represent ahb bus address bit\\[20:19\\]"]
    #[inline(always)]
    pub fn ahb_testaddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - bit2 is ahb bus test enable ,bit1 is used to choose wrtie(1) or read(0) mode. bit0 is used to choose test only once(1) or continue(0)"]
    #[inline(always)]
    pub fn ahb_testmode(&mut self) -> crate::FieldWriter<'_, AHB_TEST_SPEC, 3> {
        <crate::FieldWriter<'_, AHB_TEST_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 4:5 - The two bits represent ahb bus address bit\\[20:19\\]"]
    #[inline(always)]
    pub fn ahb_testaddr(&mut self) -> crate::FieldWriter<'_, AHB_TEST_SPEC, 2> {
        <crate::FieldWriter<'_, AHB_TEST_SPEC, 2>>::new(self, 4)
    }
}
#[doc = "`AHB_TEST` register"]
pub struct AHB_TEST_SPEC;
unsafe impl crate::RegisterSpec for AHB_TEST_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
