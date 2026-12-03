#[doc = "Register `TASK_ID` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TASK_ID` writer"]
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
    #[doc = "Bits 0:7 - Configures the task ID of channel%s."]
    #[inline(always)]
    pub fn task_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the task ID of channel%s."]
    #[inline(always)]
    pub fn task_id(&mut self) -> crate::FieldWriter<'_, TASK_ID_SPEC, 8> {
        <crate::FieldWriter<'_, TASK_ID_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`TASK_ID` register"]
pub struct TASK_ID_SPEC;
unsafe impl crate::RegisterSpec for TASK_ID_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
