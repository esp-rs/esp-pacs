#[doc = "Register `ARBIT_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ARBIT_CFG` writer"]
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
    #[doc = "Bits 0:3 - reg_arbit_priority_0"]
    #[inline(always)]
    pub fn arbit_priority_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - reg_arbit_priority_1"]
    #[inline(always)]
    pub fn arbit_priority_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - reg_arbit_priority_2"]
    #[inline(always)]
    pub fn arbit_priority_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - reg_arbit_priority_3"]
    #[inline(always)]
    pub fn arbit_priority_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bit 16 - reg_arbit_en"]
    #[inline(always)]
    pub fn arbit_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - reg_arbit_priority_0"]
    #[inline(always)]
    pub fn arbit_priority_0(&mut self) -> crate::FieldWriter<'_, ARBIT_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, ARBIT_CFG_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - reg_arbit_priority_1"]
    #[inline(always)]
    pub fn arbit_priority_1(&mut self) -> crate::FieldWriter<'_, ARBIT_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, ARBIT_CFG_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - reg_arbit_priority_2"]
    #[inline(always)]
    pub fn arbit_priority_2(&mut self) -> crate::FieldWriter<'_, ARBIT_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, ARBIT_CFG_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15 - reg_arbit_priority_3"]
    #[inline(always)]
    pub fn arbit_priority_3(&mut self) -> crate::FieldWriter<'_, ARBIT_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, ARBIT_CFG_SPEC, 4>>::new(self, 12)
    }
    #[doc = "Bit 16 - reg_arbit_en"]
    #[inline(always)]
    pub fn arbit_en(&mut self) -> crate::BitWriter<'_, ARBIT_CFG_SPEC> {
        <crate::BitWriter<'_, ARBIT_CFG_SPEC>>::new(self, 16)
    }
}
#[doc = "`ARBIT_CFG` register"]
pub struct ARBIT_CFG_SPEC;
unsafe impl crate::RegisterSpec for ARBIT_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
