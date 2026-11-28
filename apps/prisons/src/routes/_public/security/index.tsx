import { SecurityPage } from '@/features/security'
import { createFileRoute } from '@tanstack/react-router'

export const Route = createFileRoute('/_public/security/')({ component: SecurityPage })
