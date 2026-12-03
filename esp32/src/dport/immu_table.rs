#[doc = "Register `IMMU_TABLE%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IMMU_TABLE%s` writer"]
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
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn immu_table0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn immu_table0(&mut self) -> crate::FieldWriter<'_, IMMU_TABLE_SPEC, 7> {
        <crate::FieldWriter<'_, IMMU_TABLE_SPEC, 7>>::new(self, 0)
    }
}
#[doc = "`IMMU_TABLE%s` register"]
pub struct IMMU_TABLE_SPEC;
unsafe impl crate::RegisterSpec for IMMU_TABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
