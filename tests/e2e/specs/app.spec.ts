import { describe, it, expect } from '@playwright/test'

describe('Axiom E2E', () => {
  it('should load the application', async ({ page }) => {
    await page.goto('/')
    await expect(page).toHaveTitle(/Axiom/)
  })

  it('should display the sidebar', async ({ page }) => {
    await page.goto('/')
    const sidebar = page.locator('aside')
    await expect(sidebar).toBeVisible()
  })

  it('should display the chat container', async ({ page }) => {
    await page.goto('/')
    const chatContainer = page.locator(
      'text=Chat Container, text=No messages yet, text=Start a conversation',
    )
    await expect(chatContainer.first()).toBeVisible()
  })

  it('should allow typing in the message input', async ({ page }) => {
    await page.goto('/')
    const input = page.locator('textarea[placeholder*="Ask Axiom"]')
    await input.fill('Hello, Axiom!')
    await expect(input).toHaveValue('Hello, Axiom!')
  })

  it('should switch between sidebar tabs', async ({ page }) => {
    await page.goto('/')
    // Click workspace tab
    await page.locator('button:has-text("Workspace")').click()
    await expect(page.locator('text=Workspace')).toBeVisible()

    // Click sessions tab
    await page.locator('button:has-text("Sessions")').click()
    await expect(page.locator('text=Sessions')).toBeVisible()
  })
})
