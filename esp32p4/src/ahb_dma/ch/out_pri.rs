#[doc = "Register `OUT_PRI` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_PRI` writer"]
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
    #[doc = "Bits 0:3 - Configures the priority of TX channel 0.The larger of the value, the higher of the priority.."]
    #[inline(always)]
    pub fn tx_pri(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures the priority of TX channel 0.The larger of the value, the higher of the priority.."]
    #[inline(always)]
    pub fn tx_pri(&mut self) -> crate::FieldWriter<'_, OUT_PRI_SPEC, 4> {
        <crate::FieldWriter<'_, OUT_PRI_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`OUT_PRI` register"]
pub struct OUT_PRI_SPEC;
unsafe impl crate::RegisterSpec for OUT_PRI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
