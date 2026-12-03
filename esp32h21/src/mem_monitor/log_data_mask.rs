#[doc = "Register `LOG_DATA_MASK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOG_DATA_MASK` writer"]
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
    #[doc = "Bits 0:3 - byte mask enable, BIT0 mask the first byte of MEM_MONITOR_LOG_CHECK_DATA, and BIT1 mask second byte, and so on."]
    #[inline(always)]
    pub fn log_data_mask(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:3 - byte mask enable, BIT0 mask the first byte of MEM_MONITOR_LOG_CHECK_DATA, and BIT1 mask second byte, and so on."]
    #[inline(always)]
    pub fn log_data_mask(&mut self) -> crate::FieldWriter<'_, LOG_DATA_MASK_SPEC, 4> {
        <crate::FieldWriter<'_, LOG_DATA_MASK_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`LOG_DATA_MASK` register"]
pub struct LOG_DATA_MASK_SPEC;
unsafe impl crate::RegisterSpec for LOG_DATA_MASK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
