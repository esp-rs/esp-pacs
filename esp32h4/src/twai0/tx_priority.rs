#[doc = "Register `TX_PRIORITY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_PRIORITY` writer"]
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
    #[doc = "Bits 0:2 - Priority of TXT buffer 1."]
    #[inline(always)]
    pub fn txt1p(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:6 - Priority of TXT buffer 2."]
    #[inline(always)]
    pub fn txt2p(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bits 8:10 - Priority of TXT buffer 3. If number of TXT Buffers is less than 3, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt3p(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 12:14 - Priority of TXT buffer 4. If number of TXT Buffers is less than 4, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt4p(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 16:18 - Priority of TXT buffer 5. If number of TXT Buffers is less than 5, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt5p(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 20:22 - Priority of TXT buffer 6. If number of TXT Buffers is less than 6, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt6p(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 24:26 - Priority of TXT buffer 7. If number of TXT Buffers is less than 7, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt7p(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 28:30 - Priority of TXT buffer 8. If number of TXT Buffers is less than 8, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt8p(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Priority of TXT buffer 1."]
    #[inline(always)]
    pub fn txt1p(&mut self) -> crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 4:6 - Priority of TXT buffer 2."]
    #[inline(always)]
    pub fn txt2p(&mut self) -> crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bits 8:10 - Priority of TXT buffer 3. If number of TXT Buffers is less than 3, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt3p(&mut self) -> crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bits 12:14 - Priority of TXT buffer 4. If number of TXT Buffers is less than 4, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt4p(&mut self) -> crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bits 16:18 - Priority of TXT buffer 5. If number of TXT Buffers is less than 5, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt5p(&mut self) -> crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bits 20:22 - Priority of TXT buffer 6. If number of TXT Buffers is less than 6, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt6p(&mut self) -> crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3>>::new(self, 20)
    }
    #[doc = "Bits 24:26 - Priority of TXT buffer 7. If number of TXT Buffers is less than 7, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt7p(&mut self) -> crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3>>::new(self, 24)
    }
    #[doc = "Bits 28:30 - Priority of TXT buffer 8. If number of TXT Buffers is less than 8, this field is reserved and has no function."]
    #[inline(always)]
    pub fn txt8p(&mut self) -> crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, TX_PRIORITY_SPEC, 3>>::new(self, 28)
    }
}
#[doc = "`TX_PRIORITY` register"]
pub struct TX_PRIORITY_SPEC;
unsafe impl crate::RegisterSpec for TX_PRIORITY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
