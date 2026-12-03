#[doc = "Register `OUT_SCRAMBLE_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_SCRAMBLE_CH%s` writer"]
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
    pub fn out_scramble_sel_pre_ch(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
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
    pub fn out_scramble_sel_pre_ch(&mut self) -> crate::FieldWriter<'_, OUT_SCRAMBLE_CH_SPEC, 3> {
        <crate::FieldWriter<'_, OUT_SCRAMBLE_CH_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`OUT_SCRAMBLE_CH%s` register"]
pub struct OUT_SCRAMBLE_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_SCRAMBLE_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
