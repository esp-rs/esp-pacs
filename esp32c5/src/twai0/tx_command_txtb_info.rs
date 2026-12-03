#[doc = "Register `TX_COMMAND_TXTB_INFO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_COMMAND_TXTB_INFO` writer"]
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
    #[doc = "Bits 16:19 - Number of TXT buffers present in CTU CAN FD. Lowest buffer is always 1. Highest buffer is at index equal to number of present buffers."]
    #[inline(always)]
    pub fn txt_buffer_count(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Issues \"set empty\" command."]
    #[inline(always)]
    pub fn txce(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Issues \"set ready\" command."]
    #[inline(always)]
    pub fn txcr(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Issues \"set abort\" command."]
    #[inline(always)]
    pub fn txca(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 8 - Command is issued to TXT Buffer 1."]
    #[inline(always)]
    pub fn txb1(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Command is issued to TXT Buffer 2."]
    #[inline(always)]
    pub fn txb2(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Command is issued to TXT Buffer 3. If number of TXT Buffers is less than 3, this field is reserved and has no Function."]
    #[inline(always)]
    pub fn txb3(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Command is issued to TXT Buffer 4. If number of TXT Buffers is less than 4, this field is reserved and has no Function."]
    #[inline(always)]
    pub fn txb4(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Command is issued to TXT Buffer 5. If number of TXT Buffers is less than 5, this field is reserved and has no Function."]
    #[inline(always)]
    pub fn txb5(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Command is issued to TXT Buffer 6. If number of TXT Buffers is less than 6, this field is reserved and has no Function."]
    #[inline(always)]
    pub fn txb6(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Command is issued to TXT Buffer 7. If number of TXT Buffers is less than 7, this field is reserved and has no Function."]
    #[inline(always)]
    pub fn txb7(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Command is issued to TXT Buffer 8. If number of TXT Buffers is less than 8, this field is reserved and has no Function."]
    #[inline(always)]
    pub fn txb8(&mut self) -> crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC> {
        <crate::BitWriter<'_, TX_COMMAND_TXTB_INFO_SPEC>>::new(self, 15)
    }
}
#[doc = "`TX_COMMAND_TXTB_INFO` register"]
pub struct TX_COMMAND_TXTB_INFO_SPEC;
unsafe impl crate::RegisterSpec for TX_COMMAND_TXTB_INFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0004_0000;
}
