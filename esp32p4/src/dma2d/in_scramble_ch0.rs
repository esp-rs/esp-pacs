#[doc = "Register `IN_SCRAMBLE_CH0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_SCRAMBLE_CH0` writer"]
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
    #[doc = "Bits 0:2 - Scramble data before color convert : 0 : BYTE2-1-0 1 : BYTE2-0-1 2 : BYTE1-0-2 3 : BYTE1-2-0 4 : BYTE0-2-1 5 : BYTE0-1-2"]
    #[inline(always)]
    pub fn in_scramble_sel_pre_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Scramble data after color convert : 0 : BYTE2-1-0 1 : BYTE2-0-1 2 : BYTE1-0-2 3 : BYTE1-2-0 4 : BYTE0-2-1 5 : BYTE0-1-2"]
    #[inline(always)]
    pub fn in_scramble_sel_post_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Scramble data before color convert : 0 : BYTE2-1-0 1 : BYTE2-0-1 2 : BYTE1-0-2 3 : BYTE1-2-0 4 : BYTE0-2-1 5 : BYTE0-1-2"]
    #[inline(always)]
    pub fn in_scramble_sel_pre_ch(&mut self) -> crate::FieldWriter<'_, IN_SCRAMBLE_CH0_SPEC, 3> {
        <crate::FieldWriter<'_, IN_SCRAMBLE_CH0_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - Scramble data after color convert : 0 : BYTE2-1-0 1 : BYTE2-0-1 2 : BYTE1-0-2 3 : BYTE1-2-0 4 : BYTE0-2-1 5 : BYTE0-1-2"]
    #[inline(always)]
    pub fn in_scramble_sel_post_ch(&mut self) -> crate::FieldWriter<'_, IN_SCRAMBLE_CH0_SPEC, 3> {
        <crate::FieldWriter<'_, IN_SCRAMBLE_CH0_SPEC, 3>>::new(self, 3)
    }
}
#[doc = "`IN_SCRAMBLE_CH0` register"]
pub struct IN_SCRAMBLE_CH0_SPEC;
unsafe impl crate::RegisterSpec for IN_SCRAMBLE_CH0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
